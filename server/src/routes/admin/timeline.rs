use std::{
    io,
    path::{Path, PathBuf},
    process::Stdio,
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{extract::State, http::HeaderMap, Json};
use rand::{random, seq::SliceRandom};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::{fs, process::Command, time::timeout};
use uuid::Uuid;

use super::{admin_database_error, extract_admin_token, verify_admin_token, AdminError};
use crate::AppState;

#[derive(Clone, Default, Serialize)]
struct CoverRepair {
    running: bool,
    completed: bool,
    failed: bool,
    repaired: u64,
    skipped: u64,
    unresolved: u64,
}

static COVER_REPAIR: Mutex<CoverRepair> = Mutex::new(CoverRepair {
    running: false,
    completed: false,
    failed: false,
    repaired: 0,
    skipped: 0,
    unresolved: 0,
});

const VIDEO_FORMATS: &str = "mov,mp4,m4a,3gp,3g2,mj2,matroska,webm,avi,mpeg,mpegts,flv,ogv,ogg";
const COVER_FORMATS: &str =
    "image2,jpeg_pipe,png_pipe,webp_pipe,bmp_pipe,gif,avif,heif,mov,ico,mjpeg";
const DARK_PIXEL: u8 = 28;
const BLACK_PERCENT: usize = 97;

pub(super) async fn status(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<Value>, AdminError> {
    require_admin!(headers, state);
    let repair = COVER_REPAIR.lock().unwrap().clone();
    Ok(Json(
        json!({"repair": repair, "publish_timeline": state.federation.publish_timeline}),
    ))
}

pub(super) async fn start_repair(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<Value>, AdminError> {
    require_admin!(headers, state);
    let publish_timeline = state.federation.publish_timeline;
    let mut progress = COVER_REPAIR.lock().unwrap();
    if !progress.running {
        *progress = CoverRepair {
            running: true,
            ..CoverRepair::default()
        };
        tokio::spawn(async move {
            let result = repair_covers(&state).await;
            if let Err(ref error) = result {
                tracing::warn!(%error, "Timeline cover repair stopped");
            }
            let mut progress = COVER_REPAIR.lock().unwrap();
            progress.running = false;
            progress.completed = true;
            progress.failed = result.is_err();
        });
    }
    Ok(Json(
        json!({"repair": &*progress, "publish_timeline": publish_timeline}),
    ))
}

#[derive(Deserialize)]
pub(super) struct Visibility {
    federate: bool,
}

pub(super) async fn set_visibility(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<Visibility>,
) -> Result<Json<Value>, AdminError> {
    require_admin!(headers, state);
    let result = sqlx::query("UPDATE timeline_posts SET federate = ? WHERE federate <> ?")
        .bind(body.federate)
        .bind(body.federate)
        .execute(&state.db)
        .await
        .map_err(admin_database_error)?;
    tracing::info!(
        federate = body.federate,
        changed = result.rows_affected(),
        "Updated timeline federation visibility"
    );
    Ok(Json(
        json!({"changed": result.rows_affected(), "publish_timeline": state.federation.publish_timeline}),
    ))
}

async fn repair_covers(state: &AppState) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let root = Path::new(&state.config.upload_dir);
    fs::create_dir_all(root.join("permanent")).await?;
    let root = fs::canonicalize(root).await?;
    let output_dir = fs::canonicalize(root.join("permanent")).await?;
    if !output_dir.starts_with(&root) {
        return Err(
            io::Error::other("Permanent uploads directory is outside the uploads root").into(),
        );
    }

    let last_id: u64 =
        sqlx::query_scalar("SELECT COALESCE(MAX(id), CAST(0 AS UNSIGNED)) FROM timeline_media")
            .fetch_one(&state.db)
            .await?;
    let scan = "SELECT id, url, thumbnail FROM timeline_media
                WHERE id > ? AND id <= ? AND media_type = 'video' ORDER BY id LIMIT 100";
    let update = "UPDATE timeline_media SET thumbnail = ? WHERE id = ? AND media_type = 'video'
                  AND CAST(thumbnail AS BINARY) <=> CAST(? AS BINARY)";
    let mut cursor = 0;
    loop {
        let batch: Vec<(u64, String, Option<String>)> = sqlx::query_as(scan)
            .bind(cursor)
            .bind(last_id)
            .fetch_all(&state.db)
            .await?;
        if batch.is_empty() {
            break;
        }
        for (id, url, thumbnail) in batch {
            cursor = id;
            let (cover, old_black) = match repair_video(
                &root,
                &url,
                thumbnail.as_deref(),
                state.config.r2_public_url.as_deref(),
            )
            .await
            {
                Ok(CoverAction::Replace(cover, old_black)) => (cover, old_black),
                Ok(CoverAction::RemoveBlack(path)) => {
                    let result = sqlx::query(update)
                        .bind(None::<String>)
                        .bind(id)
                        .bind(&thumbnail)
                        .execute(&state.db)
                        .await?;
                    if result.rows_affected() == 1 {
                        remove_unused_cover(state, &output_dir, &path).await?;
                        COVER_REPAIR.lock().unwrap().unresolved += 1;
                    } else {
                        COVER_REPAIR.lock().unwrap().skipped += 1;
                    }
                    continue;
                }
                Ok(CoverAction::Skip) => {
                    COVER_REPAIR.lock().unwrap().skipped += 1;
                    continue;
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Err(error.into()),
                Err(error) => {
                    tracing::debug!(id, %error, "Timeline video cover could not be generated");
                    COVER_REPAIR.lock().unwrap().unresolved += 1;
                    continue;
                }
            };
            let name = format!("{}.jpg", Uuid::new_v4());
            let path = output_dir.join(&name);
            if let Err(error) = fs::write(&path, cover).await {
                let _ = fs::remove_file(&path).await;
                return Err(error.into());
            }
            let saved = sqlx::query(update)
                .bind(format!("/api/files/permanent/{name}"))
                .bind(id)
                .bind(&thumbnail)
                .execute(&state.db)
                .await;
            match saved {
                Ok(result) if result.rows_affected() == 1 => {
                    if let Some(old) = old_black {
                        remove_unused_cover(state, &output_dir, &old).await?;
                    }
                    COVER_REPAIR.lock().unwrap().repaired += 1
                }
                Ok(_) => {
                    let _ = fs::remove_file(&path).await;
                    COVER_REPAIR.lock().unwrap().skipped += 1;
                }
                Err(error) => {
                    // A lost connection can leave the result of an UPDATE unknown.
                    // Keep the file unless the database confirms it is unreferenced.
                    let reference: Result<Option<Option<String>>, _> =
                        sqlx::query_scalar("SELECT thumbnail FROM timeline_media WHERE id = ?")
                            .bind(id)
                            .fetch_optional(&state.db)
                            .await;
                    if let Ok(current) = reference {
                        let url = format!("/api/files/permanent/{name}");
                        if current.flatten().as_deref() != Some(url.as_str()) {
                            let _ = fs::remove_file(&path).await;
                        }
                    }
                    return Err(error.into());
                }
            }
        }
    }
    Ok(())
}

fn upload_file<'a>(url: &'a str, legacy_base: Option<&str>) -> Option<(&'static str, &'a str)> {
    let path = if let Some(legacy) = legacy_base
        .and_then(|base| url.strip_prefix(base.trim_end_matches('/')))
        .filter(|path| path.starts_with("/uploads/"))
    {
        legacy
    } else if let Some((scheme, rest)) = url.split_once("://") {
        if !matches!(scheme, "https" | "http") {
            return None;
        }
        // Match only a local upload key. Never connect to the URL's host.
        &rest[rest.find('/')?..]
    } else {
        url
    };
    let path = path.split(['?', '#']).next()?;
    let key = if let Some(key) = path.strip_prefix("/api/files/") {
        key.strip_prefix("uploads/").unwrap_or(key)
    } else {
        path.strip_prefix("/uploads/")?
    };
    let (class, name) = if let Some(name) = key.strip_prefix("permanent/") {
        ("permanent", name)
    } else if let Some(name) = key.strip_prefix("temporary/") {
        ("temporary", name)
    } else {
        ("", key)
    };
    let (id, ext) = name.split_once('.')?;
    if Uuid::parse_str(id).is_err()
        || ext.is_empty()
        || ext.len() > 16
        || !ext.bytes().all(|b| b.is_ascii_alphanumeric())
    {
        return None;
    }
    Some((class, name))
}

async fn local_upload(root: &Path, url: &str, legacy_base: Option<&str>) -> Option<PathBuf> {
    let (class, name) = upload_file(url, legacy_base)?;
    let classes: &[&str] = if class.is_empty() {
        &["permanent", "temporary", ""]
    } else {
        &[class]
    };
    for class in classes {
        if let Ok(path) = fs::canonicalize(root.join(class).join(name)).await {
            if path.starts_with(root) && fs::metadata(&path).await.is_ok_and(|meta| meta.is_file())
            {
                return Some(path);
            }
        }
    }
    None
}

// Only retire verified black images after the conditional database update succeeds.
// Match the filename across URL variants, including absolute URLs and query strings.
async fn remove_unused_cover(
    state: &AppState,
    directory: &Path,
    path: &Path,
) -> Result<(), sqlx::Error> {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return Ok(());
    };
    if path.parent() != Some(directory)
        || !matches!(
            path.extension()
                .and_then(|ext| ext.to_str())
                .map(str::to_ascii_lowercase)
                .as_deref(),
            Some("jpg" | "jpeg" | "png" | "webp")
        )
    {
        return Ok(());
    }
    let referenced: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM (
            SELECT 1 FROM timeline_media WHERE INSTR(url, ?) OR INSTR(thumbnail, ?)
            UNION ALL SELECT 1 FROM moment_videos WHERE INSTR(url, ?) OR INSTR(thumbnail, ?)
            UNION ALL SELECT 1 FROM moment_images WHERE INSTR(url, ?)
            UNION ALL SELECT 1 FROM users WHERE INSTR(avatar, ?)
            UNION ALL SELECT 1 FROM `groups` WHERE INSTR(avatar, ?)
            LIMIT 1
        ) AS refs",
    )
    .bind(name)
    .bind(name)
    .bind(name)
    .bind(name)
    .bind(name)
    .bind(name)
    .bind(name)
    .fetch_one(&state.db)
    .await?;
    if referenced == 0 {
        if let Err(error) = fs::remove_file(path).await {
            if error.kind() != io::ErrorKind::NotFound {
                tracing::warn!(%error, "Failed to retire unused black cover");
            }
        }
    }
    Ok(())
}

enum CoverAction {
    Skip,
    Replace(Vec<u8>, Option<PathBuf>),
    RemoveBlack(PathBuf),
}

async fn repair_video(
    root: &Path,
    url: &str,
    thumbnail: Option<&str>,
    legacy_base: Option<&str>,
) -> io::Result<CoverAction> {
    let mut black = None;
    if let Some(cover) = thumbnail.filter(|url| !url.trim().is_empty()) {
        if upload_file(cover, legacy_base).is_none() {
            return Ok(CoverAction::Skip);
        }
        if let Some(path) = local_upload(root, cover, legacy_base).await {
            if cover_is_usable(&path).await? {
                return Ok(CoverAction::Skip);
            }
            black = Some(path);
        }
    }
    let Some(video) = local_upload(root, url, legacy_base).await else {
        return Ok(black.map_or(CoverAction::Skip, CoverAction::RemoveBlack));
    };
    match (make_cover(&video).await, black) {
        (Ok(cover), old) => Ok(CoverAction::Replace(cover, old)),
        (Err(error), Some(old)) if error.kind() != io::ErrorKind::NotFound => {
            Ok(CoverAction::RemoveBlack(old))
        }
        (Err(error), _) => Err(error),
    }
}

fn ffmpeg() -> Command {
    let mut command = Command::new("ffmpeg");
    command
        .args([
            "-nostdin",
            "-v",
            "error",
            "-threads",
            "1",
            "-filter_threads",
            "1",
            "-protocol_whitelist",
            "file",
        ])
        .stderr(Stdio::null())
        .kill_on_drop(true);
    command
}

async fn cover_is_usable(path: &Path) -> io::Result<bool> {
    let output = timeout(
        Duration::from_secs(5),
        ffmpeg()
            .args(["-format_whitelist", COVER_FORMATS, "-i"])
            .arg(path)
            .args([
                "-map",
                "0:V:0",
                "-frames:v",
                "1",
                "-vf",
                "scale=64:64,format=gray",
                "-threads",
                "1",
                "-f",
                "rawvideo",
                "pipe:1",
            ])
            .output(),
    )
    .await??;
    if !output.status.success() || output.stdout.len() != 64 * 64 {
        return Err(io::Error::other(
            "ffmpeg could not inspect the existing cover",
        ));
    }
    let dark = output
        .stdout
        .iter()
        .filter(|&&pixel| pixel < DARK_PIXEL)
        .count();
    Ok(dark * 100 < output.stdout.len() * BLACK_PERCENT)
}

async fn video_duration(path: &Path) -> Option<f64> {
    let output = timeout(
        Duration::from_secs(5),
        Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-protocol_whitelist",
                "file",
                "-format_whitelist",
                VIDEO_FORMATS,
                "-show_entries",
                "format=duration",
                "-of",
                "default=nw=1:nk=1",
            ])
            .arg(path)
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .output(),
    )
    .await
    .ok()?
    .ok()?;
    let duration: f64 = std::str::from_utf8(&output.stdout)
        .ok()?
        .trim()
        .parse()
        .ok()?;
    (output.status.success() && duration.is_finite() && duration > 0.0).then_some(duration)
}

async fn sample_cover(path: &Path, window: Option<(f64, f64)>) -> io::Result<Option<Vec<u8>>> {
    // Detect black frames on full-range luma before encoding, using the same
    // threshold as existing covers. The metadata filter drops black frames.
    let filter = format!(
        "scale=640:640:force_original_aspect_ratio=decrease:out_range=full,format=yuvj444p,blackframe=amount=0:threshold={DARK_PIXEL},metadata=mode=select:key=lavfi.blackframe.pblack:function=less:value={BLACK_PERCENT}"
    );
    let mut command = ffmpeg();
    if let Some((start, length)) = window {
        command.args(["-ss", &format!("{start:.3}"), "-t", &format!("{length:.3}")]);
    }
    let output = command
        .args(["-format_whitelist", VIDEO_FORMATS, "-i"])
        .arg(path)
        .args([
            "-map",
            "0:V:0",
            "-frames:v",
            "1",
            "-vf",
            &filter,
            "-c:v",
            "mjpeg",
            "-pix_fmt",
            "yuvj444p",
            "-threads",
            "1",
            "-f",
            "image2pipe",
            "pipe:1",
        ])
        .output()
        .await?;
    Ok((output.status.success() && !output.stdout.is_empty()).then_some(output.stdout))
}

async fn make_cover(path: &Path) -> io::Result<Vec<u8>> {
    timeout(Duration::from_secs(45), async {
        let sample = |window| async move {
            match timeout(Duration::from_secs(3), sample_cover(path, Some(window))).await {
                Ok(result) => result,
                Err(_) => Ok(None),
            }
        };
        if let Some(cover) = sample((0.0, 0.001)).await? {
            return Ok(cover);
        }
        if let Some(duration) = video_duration(path).await {
            // Spread random seeks across the video so a long black intro or outro
            // does not make every attempt land in the same part of the file.
            let mut segments = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
            segments.shuffle(&mut rand::thread_rng());
            for segment in segments {
                let start =
                    duration * (f64::from(segment) + random::<f64>()) / segments.len() as f64;
                if let Some(cover) = sample((start, 0.5)).await? {
                    return Ok(cover);
                }
            }
        }
        // Look for short scenes missed by random seeks and handle unseekable
        // formats. The per-video timeout also bounds this sequential fallback.
        sample_cover(path, None)
            .await?
            .ok_or_else(|| io::Error::other("ffmpeg found no usable non-black video frame"))
    })
    .await?
}
