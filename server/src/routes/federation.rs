use std::{
    collections::BTreeMap,
    net::{IpAddr, Ipv4Addr},
    sync::Arc,
    time::Duration,
};

use axum::{
    extract::{Query, State},
    http::{header, StatusCode},
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{auth::middleware::AuthUser, AppState};

type ApiResult<T> = Result<Json<T>, StatusCode>;

#[derive(Default)]
pub struct FederationConfig {
    pub domain: Option<String>,
    pub publish_timeline: bool,
}

impl FederationConfig {
    pub fn load() -> Self {
        let domain = std::env::var("FEDERATION_DOMAIN")
            .ok()
            .map(|value| value.trim().to_ascii_lowercase())
            .filter(|value| !value.is_empty());
        let publish_timeline = std::env::var("FEDERATION_PUBLISH_TIMELINE")
            .is_ok_and(|value| value.eq_ignore_ascii_case("true"));
        assert!(
            domain.as_deref().is_none_or(valid_domain),
            "Invalid FEDERATION_DOMAIN"
        );
        assert!(
            !publish_timeline || domain.is_some(),
            "Timeline federation requires FEDERATION_DOMAIN"
        );
        Self {
            domain,
            publish_timeline,
        }
    }
}

pub fn valid_domain(domain: &str) -> bool {
    domain.len() <= 253
        && domain.contains('.')
        && domain.parse::<IpAddr>().is_err()
        && domain
            .rsplit('.')
            .next()
            .is_some_and(|label| label.bytes().any(|byte| byte.is_ascii_lowercase()))
        && domain.split('.').all(|part| {
            !part.is_empty()
                && part.len() <= 63
                && !part.starts_with('-')
                && !part.ends_with('-')
                && part
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        })
}

#[derive(Deserialize)]
pub struct WebFinger {
    resource: String,
}

pub async fn webfinger(
    State(state): State<Arc<AppState>>,
    Query(query): Query<WebFinger>,
) -> Result<([(header::HeaderName, &'static str); 1], Json<Value>), StatusCode> {
    let domain = state
        .federation
        .domain
        .as_deref()
        .ok_or(StatusCode::NOT_FOUND)?;
    let account = query
        .resource
        .strip_prefix("acct:")
        .ok_or(StatusCode::BAD_REQUEST)?;
    let (username, host) = account.rsplit_once('@').ok_or(StatusCode::BAD_REQUEST)?;
    if host != domain || username.is_empty() {
        return Err(StatusCode::NOT_FOUND);
    }
    let row: Option<(String, String, String, String)> =
        sqlx::query_as("SELECT id, username, ik_pub, kem_pub FROM users WHERE username = ?")
            .bind(username)
            .fetch_optional(&state.db)
            .await
            .map_err(database_error)?;
    let (id, username, ik, signing_key) = row.ok_or(StatusCode::NOT_FOUND)?;
    Ok((
        [(header::CONTENT_TYPE, "application/jrd+json")],
        Json(json!({
            "subject": format!("acct:{username}@{domain}"),
            "properties": {
                "https://paperphoneplus.org/ns/user-id": id,
                "https://paperphoneplus.org/ns/identity-key": ik,
                "https://paperphoneplus.org/ns/signing-key": signing_key
            }
        })),
    ))
}

#[derive(Deserialize, Serialize)]
pub struct TimelinePost {
    id: u64,
    text_content: String,
    is_anonymous: bool,
    created_at: i64,
    username: Option<String>,
    media: Vec<TimelineMedia>,
    like_count: i64,
}

#[derive(Deserialize, Serialize)]
struct TimelineMedia {
    url: String,
    media_type: String,
    thumbnail: Option<String>,
    duration: u16,
}

#[derive(Deserialize)]
pub struct Cursor {
    before: Option<u64>,
}

pub async fn export_timeline(
    State(state): State<Arc<AppState>>,
    Query(cursor): Query<Cursor>,
) -> ApiResult<Vec<TimelinePost>> {
    if !state.federation.publish_timeline {
        return Err(StatusCode::NOT_FOUND);
    }
    let posts: Vec<(u64, String, i8, chrono::NaiveDateTime, String, i64)> = sqlx::query_as(
        "SELECT p.id, p.text_content, p.is_anonymous, p.created_at, u.username,
         (SELECT COUNT(*) FROM timeline_likes WHERE post_id = p.id)
         FROM timeline_posts p JOIN users u ON u.id = p.user_id
         WHERE p.federate = 1 AND p.id < ? ORDER BY p.id DESC LIMIT 20",
    )
    .bind(cursor.before.unwrap_or(u64::MAX))
    .fetch_all(&state.db)
    .await
    .map_err(database_error)?;
    let mut page = Vec::with_capacity(posts.len());
    for (id, text_content, anonymous, created, username, like_count) in posts {
        let media: Vec<(String, String, Option<String>, u16)> = sqlx::query_as(
            "SELECT url, media_type, thumbnail, duration FROM timeline_media WHERE post_id = ? ORDER BY sort_order LIMIT 50"
        ).bind(id).fetch_all(&state.db).await.map_err(database_error)?;
        page.push(TimelinePost {
            id,
            text_content,
            is_anonymous: anonymous == 1,
            created_at: created.and_utc().timestamp_millis(),
            username: (anonymous != 1).then_some(username),
            like_count,
            media: media
                .into_iter()
                .filter_map(|(url, media_type, thumbnail, duration)| {
                    Some(TimelineMedia {
                        url: export_upload(&url)?,
                        media_type,
                        thumbnail: thumbnail.as_deref().and_then(export_upload),
                        duration,
                    })
                })
                .collect(),
        });
    }
    Ok(Json(page))
}

pub async fn timeline_servers(state: &AppState) -> Result<BTreeMap<String, bool>, sqlx::Error> {
    let servers: Vec<(String, bool)> = sqlx::query_as(
        "SELECT CONVERT(domain USING utf8mb4), enabled FROM federation_timeline_servers",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(servers.into_iter().collect())
}

pub async fn sources(State(state): State<Arc<AppState>>, _user: AuthUser) -> ApiResult<Value> {
    let hosts = timeline_servers(&state)
        .await
        .map_err(database_error)?
        .into_iter()
        .filter_map(|(host, enabled)| enabled.then_some(host))
        .collect::<Vec<_>>();
    Ok(Json(
        json!({"servers": hosts, "publish_timeline": state.federation.publish_timeline, "group_chat": state.federation.domain.is_some()}),
    ))
}

#[derive(Deserialize)]
pub struct RemoteCursor {
    server: String,
    before: Option<u64>,
}

pub async fn remote_timeline(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Query(cursor): Query<RemoteCursor>,
) -> ApiResult<Vec<TimelinePost>> {
    let host = cursor.server;
    if !valid_domain(&host)
        || timeline_servers(&state)
            .await
            .map_err(database_error)?
            .get(&host)
            != Some(&true)
    {
        return Err(StatusCode::FORBIDDEN);
    }

    let client = peer_client(&host).await?;
    let mut request = client.get(format!("https://{host}/federation/v1/timeline"));
    if let Some(before) = cursor.before {
        request = request.query(&[("before", before)]);
    }
    let mut posts: Vec<TimelinePost> = peer_json(&host, request, 1_048_576)
        .await?
        .ok_or(StatusCode::BAD_GATEWAY)?;
    posts.truncate(20);
    for post in &mut posts {
        post.username = post
            .username
            .take()
            .filter(|_| !post.is_anonymous)
            .map(|name| format!("{name}@{host}"));
        post.media.truncate(50);
        post.media.retain_mut(|media| {
            media.thumbnail = media
                .thumbnail
                .take()
                .and_then(|url| media_url(&host, &url));
            let Some(url) = media_url(&host, &media.url) else {
                return false;
            };
            media.url = url;
            true
        });
    }
    Ok(Json(posts))
}

pub async fn discover_user(
    state: &AppState,
    username: &str,
    host: &str,
) -> Result<Option<Value>, StatusCode> {
    if !valid_domain(host) || username.is_empty() || username.chars().count() > 64 {
        return Ok(None);
    }
    let allowed: Option<bool> =
        sqlx::query_scalar("SELECT enabled FROM federation_timeline_servers WHERE domain = ?")
            .bind(host)
            .fetch_optional(&state.db)
            .await
            .map_err(database_error)?;
    if allowed != Some(true) {
        return Ok(None);
    }

    #[derive(Deserialize)]
    struct Account {
        subject: String,
        properties: BTreeMap<String, String>,
    }
    let subject = format!("acct:{username}@{host}");
    let client = peer_client(host).await?;
    let request = client
        .get(format!("https://{host}/.well-known/webfinger"))
        .query(&[("resource", &subject)]);
    let Some(account): Option<Account> = peer_json(host, request, 16_384).await? else {
        return Ok(None);
    };
    if account.subject != subject {
        return Ok(None);
    }
    let Some(remote_id) = account
        .properties
        .get("https://paperphoneplus.org/ns/user-id")
        .and_then(|value| uuid::Uuid::parse_str(value).ok())
    else {
        return Ok(None);
    };
    Ok(Some(json!({
        "id": format!("{remote_id}@{host}"),
        "username": username,
        "nickname": username,
        "remote_domain": host,
        "ik_pub": account.properties.get("https://paperphoneplus.org/ns/identity-key"),
        "kem_pub": account.properties.get("https://paperphoneplus.org/ns/signing-key"),
    })))
}

pub(super) async fn peer_client(host: &str) -> Result<reqwest::Client, StatusCode> {
    // Pin the connection to a validated public IPv4 address and keep HTTPS
    // certificate verification tied to the configured DNS name.
    let started = std::time::Instant::now();
    let target = tokio::time::timeout(
        Duration::from_secs(10),
        tokio::net::lookup_host((host, 443)),
    )
    .await
    .map_err(|_| {
        tracing::warn!(host, "Federation DNS lookup timed out after 10s");
        StatusCode::BAD_GATEWAY
    })?
    .map_err(|error| {
        tracing::warn!(host, %error, "Federation DNS lookup failed");
        StatusCode::BAD_GATEWAY
    })?
    .find(|addr| matches!(addr.ip(), IpAddr::V4(ip) if public_ipv4(ip)))
    .ok_or_else(|| {
        tracing::warn!(host, "Federation DNS returned no public IPv4 address");
        StatusCode::BAD_GATEWAY
    })?;
    tracing::debug!(host, %target, elapsed_ms = started.elapsed().as_millis(), "Federation DNS resolved");
    reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(15))
        .resolve(host, target)
        .build()
        .map_err(|error| {
            tracing::warn!(host, ?error, "Federation client initialization failed");
            StatusCode::BAD_GATEWAY
        })
}

pub(super) async fn send_peer_request(
    host: &str,
    request: reqwest::RequestBuilder,
) -> Result<reqwest::Response, StatusCode> {
    let started = std::time::Instant::now();
    let response = request.send().await.map_err(|error| {
        // WebFinger URLs contain account names. Keep the underlying TLS/IO cause only.
        tracing::warn!(host, elapsed_ms = started.elapsed().as_millis(),
            timeout = error.is_timeout(), error = ?error.without_url(), "Federation request failed");
        StatusCode::BAD_GATEWAY
    })?;
    let status = response.status();
    let elapsed_ms = started.elapsed().as_millis();
    if !status.is_success() && status != reqwest::StatusCode::NOT_FOUND {
        tracing::warn!(host, %status, elapsed_ms, "Federation peer returned an error");
        return Err(StatusCode::BAD_GATEWAY);
    }
    tracing::debug!(host, %status, elapsed_ms, "Federation response received");
    Ok(response)
}

pub(super) async fn peer_json<D: serde::de::DeserializeOwned>(
    host: &str,
    request: reqwest::RequestBuilder,
    limit: usize,
) -> Result<Option<D>, StatusCode> {
    let mut response = send_peer_request(host, request).await?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    let mut payload = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|error| {
        tracing::warn!(host, error = ?error.without_url(), "Federation body read failed");
        StatusCode::BAD_GATEWAY
    })? {
        if payload.len() + chunk.len() > limit {
            tracing::warn!(host, limit, "Federation response too large");
            return Err(StatusCode::BAD_GATEWAY);
        }
        payload.extend(chunk);
    }
    serde_json::from_slice(&payload).map(Some).map_err(|error| {
        tracing::warn!(
            host,
            line = error.line(),
            column = error.column(),
            "Invalid federation JSON"
        );
        StatusCode::BAD_GATEWAY
    })
}

fn media_url(host: &str, value: &str) -> Option<String> {
    Some(format!("https://{host}{}", permanent_upload(value)?))
}

pub(super) fn export_upload(value: &str) -> Option<String> {
    if let Some(path) = permanent_upload(value) {
        return Some(path.to_owned());
    }
    let url = reqwest::Url::parse(value).ok()?;
    permanent_upload(url.path()).map(str::to_owned)
}

fn permanent_upload(value: &str) -> Option<&str> {
    let file = value.strip_prefix("/api/files/permanent/")?;
    let (id, extension) = file.rsplit_once('.')?;
    (uuid::Uuid::parse_str(id).is_ok()
        && !extension.is_empty()
        && extension.bytes().all(|byte| byte.is_ascii_alphanumeric()))
    .then_some(value)
}

fn public_ipv4(ip: Ipv4Addr) -> bool {
    match ip.octets() {
        [0 | 10 | 127 | 224..=255, ..]
        | [100, 64..=127, ..]
        | [169, 254, ..]
        | [172, 16..=31, ..]
        | [192, 0 | 168, ..]
        | [198, 18 | 19, ..]
        | [198, 51, 100, _]
        | [203, 0, 113, _] => false,
        _ => true,
    }
}

pub(super) fn database_error(error: sqlx::Error) -> StatusCode {
    tracing::error!(%error, "Federation database operation failed");
    StatusCode::INTERNAL_SERVER_ERROR
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn federation_limits_domains_and_media_paths() {
        assert!(valid_domain("paper.example.org"));
        for host in [
            "127.0.0.1",
            "localhost",
            "example.org:8443",
            "example.org/path",
            "example.org.",
        ] {
            assert!(!valid_domain(host), "{host}");
        }
        for ip in ["127.0.0.1", "10.0.0.1", "169.254.169.254", "100.64.1.1"] {
            assert!(!public_ipv4(ip.parse().unwrap()), "{ip}");
        }
        assert!(public_ipv4("1.1.1.1".parse().unwrap()));

        let path = "/api/files/permanent/2aff24a0-408e-43d9-869e-3a6e74759170.png";
        assert_eq!(
            export_upload(&format!("https://paper.example.org{path}")).as_deref(),
            Some(path)
        );
        assert_eq!(
            media_url("paper.example.org", path),
            Some(format!("https://paper.example.org{path}"))
        );
        assert!(media_url(
            "paper.example.org",
            &format!("https://elsewhere.example.org{path}")
        )
        .is_none());
        assert!(media_url(
            "paper.example.org",
            "/api/files/permanent/../temporary/file.png"
        )
        .is_none());
    }
    #[tokio::test]
    #[ignore = "requires PP_GROUP_TEST_MYSQL_SOCKET pointing to an isolated local MySQL instance"]
    async fn timeline_visibility_and_admin_repair() {
        let _ = tracing_subscriber::fmt().with_test_writer().try_init();
        use axum::{
            body::{to_bytes, Body},
            http::Request,
            routing::get,
            Router,
        };
        use tower::ServiceExt;

        async fn call(
            app: &Router,
            method: &str,
            path: &str,
            bearer: &str,
            body: Value,
        ) -> (StatusCode, Value) {
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method(method)
                        .uri(path)
                        .header("authorization", format!("Bearer {bearer}"))
                        .header("content-type", "application/json")
                        .body(Body::from(body.to_string()))
                        .unwrap(),
                )
                .await
                .unwrap();
            let status = response.status();
            let body = to_bytes(response.into_body(), 1_000_000).await.unwrap();
            (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
        }

        let socket = std::env::var("PP_GROUP_TEST_MYSQL_SOCKET").unwrap();
        let options = sqlx::mysql::MySqlConnectOptions::new()
            .socket(&socket)
            .username("root")
            .charset("utf8mb4");
        let admin = sqlx::MySqlPool::connect_with(options.clone())
            .await
            .unwrap();
        let database = format!("pp_fed_test_{}", uuid::Uuid::new_v4().simple());
        sqlx::query(&format!("CREATE DATABASE `{database}`"))
            .execute(&admin)
            .await
            .unwrap();
        let db = sqlx::MySqlPool::connect_with(options.database(&database))
            .await
            .unwrap();
        crate::db::mysql::run_schema(&db).await;
        for user in ["a", "b", "c"] {
            sqlx::query("INSERT INTO users (id, username, nickname, password, ik_pub, spk_pub, spk_sig, kem_pub)
                        VALUES (?, ?, ?, '', '', '', '', '')")
                .bind(user).bind(user).bind(user).execute(&db).await.unwrap();
        }
        sqlx::query(
            "INSERT INTO friends (user_id, friend_id, status) VALUES
                        ('a','b','accepted'), ('a','c','accepted'), ('c','a','pending')",
        )
        .execute(&db)
        .await
        .unwrap();

        let mut config = crate::config::Config::from_env();
        let test_uploads = std::env::temp_dir().join(&database);
        tokio::fs::create_dir_all(test_uploads.join("permanent"))
            .await
            .unwrap();
        config.upload_dir = test_uploads.to_string_lossy().into_owned();
        config.admin_password = "test-admin".into();
        config.jwt_secret = "test-application".into();
        let token = crate::auth::jwt::sign_token("a", "a", None, &config.jwt_secret);
        let state = Arc::new(AppState {
            redis: crate::db::redis::create_redis_pool(&config),
            config,
            db: db.clone(),
            ws_clients: Default::default(),
            federation: FederationConfig {
                domain: Some("paper.example.org".into()),
                publish_timeline: true,
            },
        });
        let app = Router::new()
            .nest("/api", crate::routes::api_router())
            .nest("/admin", crate::routes::admin::router())
            .route("/.well-known/webfinger", get(webfinger))
            .route("/federation/v1/timeline", get(export_timeline))
            .with_state(state);
        for (text, anonymous, federate) in [
            ("local", false, false),
            ("public", false, true),
            ("anonymous", true, true),
        ] {
            assert_eq!(
                call(
                    &app,
                    "POST",
                    "/api/timeline",
                    &token,
                    json!({
                        "text_content": text, "is_anonymous": anonymous, "federate": federate
                    })
                )
                .await
                .0,
                StatusCode::CREATED
            );
        }
        let (status, public) = call(&app, "GET", "/federation/v1/timeline", "", Value::Null).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(public.as_array().unwrap().len(), 2);
        assert_eq!(public[0]["text_content"], "anonymous");
        assert_eq!(public[0]["username"], Value::Null);
        assert!(public[0].get("user_id").is_none());
        assert_eq!(public[1]["username"], "a");
        let (_, identity) = call(
            &app,
            "GET",
            "/.well-known/webfinger?resource=acct%3Aa%40paper.example.org",
            "",
            Value::Null,
        )
        .await;
        assert_eq!(identity["subject"], "acct:a@paper.example.org");

        assert_eq!(
            call(&app, "POST", "/admin/api/friends/repair", &token, json!({}))
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        let (_, login) = call(
            &app,
            "POST",
            "/admin/api/login",
            "",
            json!({"password": "test-admin"}),
        )
        .await;
        let administrator = login["token"].as_str().unwrap();
        for (path, body) in [
            ("/admin/api/timeline/covers", Value::Null),
            ("/admin/api/timeline/visibility", json!({"federate": true})),
        ] {
            assert_eq!(
                call(&app, "POST", path, &token, body).await.0,
                StatusCode::UNAUTHORIZED
            );
        }
        for (federate, changed, exported) in [(false, 2, 0), (true, 3, 3), (true, 0, 3)] {
            let (status, update) = call(
                &app,
                "POST",
                "/admin/api/timeline/visibility",
                administrator,
                json!({"federate": federate}),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{update}");
            assert_eq!(update["changed"], changed);
            let (_, feed) = call(&app, "GET", "/federation/v1/timeline", "", Value::Null).await;
            assert_eq!(feed.as_array().unwrap().len(), exported);
        }

        let file = format!("{}.mp4", uuid::Uuid::new_v4());
        let black_video = format!("{}.mp4", uuid::Uuid::new_v4());
        let black_cover = format!("{}.jpg", uuid::Uuid::new_v4());
        let good_cover = format!("{}.jpg", uuid::Uuid::new_v4());
        for (name, source, encoder) in [
            (
                &file,
                "color=black:s=32x32:d=1[a];color=red:s=32x32:d=1[b];[a][b]concat=n=2:v=1:a=0",
                "mpeg4",
            ),
            (&black_video, "color=black:s=32x32:d=0.5", "mpeg4"),
            (&black_cover, "color=black:s=32x32:d=0.04", "mjpeg"),
            (&good_cover, "color=red:s=32x32:d=0.04", "mjpeg"),
        ] {
            assert!(tokio::process::Command::new("ffmpeg")
                .args(["-v", "error", "-f", "lavfi", "-i", source, "-c:v", encoder])
                .arg(test_uploads.join("permanent").join(name))
                .status()
                .await
                .unwrap()
                .success());
        }
        let post: u64 =
            sqlx::query_scalar("SELECT id FROM timeline_posts WHERE text_content = 'public'")
                .fetch_one(&db)
                .await
                .unwrap();
        let video_url = format!("/api/files/permanent/{file}");
        let black_url = format!("/api/files/permanent/{black_video}");
        let old_cover = format!("/api/files/permanent/{black_cover}");
        // Both URL forms refer to the same local JPEG created above.
        let legacy_cover = format!("https://paper.example.org{old_cover}?v=1");
        let good_url = format!("/api/files/permanent/{good_cover}");
        for (url, kind, cover) in [
            (video_url.as_str(), "video", None),
            (video_url.as_str(), "video", Some(old_cover.as_str())),
            (video_url.as_str(), "video", Some(good_url.as_str())),
            (video_url.as_str(), "image", None),
            ("https://another.example/video.mp4", "video", None),
            (black_url.as_str(), "video", Some(legacy_cover.as_str())),
        ] {
            sqlx::query("INSERT INTO timeline_media (post_id, url, media_type, thumbnail) VALUES (?, ?, ?, ?)")
                .bind(post).bind(url).bind(kind).bind(cover).execute(&db).await.unwrap();
        }
        for (expected, skipped) in [(2, 2), (0, 4)] {
            let (status, _) = call(
                &app,
                "POST",
                "/admin/api/timeline/covers",
                administrator,
                Value::Null,
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            let progress = tokio::time::timeout(std::time::Duration::from_secs(15), async {
                loop {
                    let (_, data) = call(
                        &app,
                        "GET",
                        "/admin/api/timeline",
                        administrator,
                        Value::Null,
                    )
                    .await;
                    if data["repair"]["completed"] == true {
                        break data["repair"].clone();
                    }
                    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                }
            })
            .await
            .unwrap();
            assert_eq!(progress["failed"], false, "{progress}");
            assert_eq!(progress["repaired"], expected);
            assert_eq!(progress["skipped"], skipped);
            assert_eq!(progress["unresolved"], 1);
        }
        let covers: Vec<Option<String>> = sqlx::query_scalar(
            "SELECT thumbnail FROM timeline_media WHERE post_id = ? ORDER BY id",
        )
        .bind(post)
        .fetch_all(&db)
        .await
        .unwrap();
        let cover = covers[0].as_deref().unwrap();
        for repaired in &covers[..2] {
            let url = repaired.as_deref().unwrap();
            assert_ne!(url, old_cover);
            let jpeg = tokio::fs::read(test_uploads.join(url.strip_prefix("/api/files/").unwrap()))
                .await
                .unwrap();
            let image = image::load_from_memory(&jpeg).unwrap().to_rgb8();
            assert!(image
                .pixels()
                .all(|pixel| pixel[0] > 200 && pixel[1] < 30 && pixel[2] < 30));
        }
        assert_eq!(covers[2].as_deref(), Some(good_url.as_str()));
        assert_eq!(covers[3..], [None, None, None]);
        assert!(!test_uploads.join("permanent").join(&black_cover).exists());
        assert!(test_uploads.join("permanent").join(&good_cover).exists());
        let (_, feed) = call(&app, "GET", "/federation/v1/timeline", "", Value::Null).await;
        let public_post = feed
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == post)
            .unwrap();
        assert!(public_post["media"]
            .as_array()
            .unwrap()
            .iter()
            .any(|media| media["thumbnail"] == cover));
        tokio::fs::remove_dir_all(&test_uploads).await.unwrap();

        sqlx::query("UPDATE users SET last_online_at='2026-12-10 01:02:03' WHERE id='a'")
            .execute(&db)
            .await
            .unwrap();
        let (status, directory) = call(
            &app,
            "GET",
            "/admin/api/directory",
            administrator,
            Value::Null,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(directory["users"].as_array().unwrap().len(), 3);
        let users = directory["users"].as_array().unwrap();
        let alice = users.iter().find(|user| user["id"] == "a").unwrap();
        let bob = users.iter().find(|user| user["id"] == "b").unwrap();
        let online = chrono::DateTime::parse_from_rfc3339("2026-12-10T01:02:03Z").unwrap();
        assert_eq!(alice["last_online_at"], online.timestamp_millis());
        assert_eq!(bob["last_online_at"], Value::Null);

        let (_, repaired) = call(
            &app,
            "POST",
            "/admin/api/friends/repair",
            administrator,
            json!({"user_id":"b"}),
        )
        .await;
        assert_eq!(repaired["repaired"], 1);
        let (_, repeated) = call(
            &app,
            "POST",
            "/admin/api/friends/repair",
            administrator,
            json!({}),
        )
        .await;
        assert_eq!(repeated["repaired"], 0);
        let relationship: String =
            sqlx::query_scalar("SELECT status FROM friends WHERE user_id='c' AND friend_id='a'")
                .fetch_one(&db)
                .await
                .unwrap();
        assert_eq!(relationship, "pending");
        assert_eq!(
            call(
                &app,
                "POST",
                "/admin/api/federation/servers",
                administrator,
                json!({
                    "domain":"peer.example.org", "enabled":false
                })
            )
            .await
            .0,
            StatusCode::OK
        );
        let (status, accounts) = call(
            &app,
            "GET",
            "/api/users/search?q=bob1%40peer.example.org",
            &token,
            Value::Null,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(accounts, json!([]));

        use crate::routes::calls::{local_call_peer, local_group_call_recipients};
        assert!(local_call_peer(&db, "a", "b").await.unwrap());
        assert!(!local_call_peer(&db, "a", "a@peer.example.org")
            .await
            .unwrap());
        sqlx::query("INSERT INTO user_blocks (user_id, blocked_id) VALUES ('b','a')")
            .execute(&db)
            .await
            .unwrap();
        assert!(!local_call_peer(&db, "a", "b").await.unwrap());

        sqlx::query("INSERT INTO `groups` (id, name, owner_id) VALUES ('group-test','test','a')")
            .execute(&db)
            .await
            .unwrap();
        sqlx::query("INSERT INTO group_members (group_id, user_id) VALUES ('group-test','a'), ('group-test','b')")
            .execute(&db).await.unwrap();
        assert_eq!(
            local_group_call_recipients(&db, "group-test", "a")
                .await
                .unwrap(),
            vec!["b"]
        );
        assert!(local_group_call_recipients(&db, "group-test", "c")
            .await
            .unwrap()
            .is_empty());

        let (status, sources) =
            call(&app, "GET", "/api/federation/sources", &token, Value::Null).await;
        assert_eq!(status, StatusCode::OK, "{sources}");
        assert_eq!(sources["servers"], json!([]));

        db.close().await;
        sqlx::query(&format!("DROP DATABASE `{database}`"))
            .execute(&admin)
            .await
            .unwrap();
    }
}
