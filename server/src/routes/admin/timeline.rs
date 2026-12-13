use std::{
    io,
    path::{Path, PathBuf},
    process::Stdio,
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{extract::State, http::HeaderMap, Json};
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

const MISSING_COVER: &str = "media_type = 'video' AND (thumbnail IS NULL OR TRIM(thumbnail) = '')";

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
    let scan = format!("SELECT id, url FROM timeline_media WHERE id > ? AND id <= ? AND {MISSING_COVER} ORDER BY id LIMIT 100");
    let update =
        format!("UPDATE timeline_media SET thumbnail = ? WHERE id = ? AND {MISSING_COVER}");
    let mut cursor = 0;
    loop {
        let batch: Vec<(u64, String)> = sqlx::query_as(&scan)
            .bind(cursor)
            .bind(last_id)
            .fetch_all(&state.db)
            .await?;
        if batch.is_empty() {
            break;
        }
        for (id, url) in batch {
            cursor = id;
            let cover = match make_cover(&root, &url, state.config.r2_public_url.as_deref()).await {
                Ok(Some(cover)) => cover,
                Ok(None) => {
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
            let saved = sqlx::query(&update)
                .bind(format!("/api/files/permanent/{name}"))
                .bind(id)
                .execute(&state.db)
                .await;
            match saved {
                Ok(result) if result.rows_affected() == 1 => {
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
    let key = if let Some(key) = url.strip_prefix("/api/files/") {
        key.strip_prefix("uploads/").unwrap_or(key)
    } else {
        url.strip_prefix(legacy_base?.trim_end_matches('/'))?
            .strip_prefix("/uploads/")?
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

async fn local_video(root: &Path, url: &str, legacy_base: Option<&str>) -> Option<PathBuf> {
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

async fn make_cover(
    root: &Path,
    url: &str,
    legacy_base: Option<&str>,
) -> io::Result<Option<Vec<u8>>> {
    let Some(path) = local_video(root, url, legacy_base).await else {
        return Ok(None);
    };
    let output = timeout(
        Duration::from_secs(30),
        Command::new("ffmpeg")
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
                "-format_whitelist",
                "mov,mp4,m4a,3gp,3g2,mj2,matroska,webm,avi,mpeg,mpegts,flv,ogv,ogg",
                "-i",
            ])
            .arg(path)
            .args([
                "-map",
                "0:V:0",
                "-frames:v",
                "1",
                "-vf",
                "scale=640:640:force_original_aspect_ratio=decrease",
                "-c:v",
                "mjpeg",
                "-threads",
                "1",
                "-f",
                "image2pipe",
                "pipe:1",
            ])
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .output(),
    )
    .await??;
    if !output.status.success() || output.stdout.is_empty() {
        return Err(io::Error::other("ffmpeg did not produce a video frame"));
    }
    Ok(Some(output.stdout))
}
