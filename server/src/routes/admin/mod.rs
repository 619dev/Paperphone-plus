use std::sync::Arc;
use axum::{
    Router, routing::{get, post, delete},
    extract::{State, Path, Query},
    Json, response::Html,
};
use serde::Deserialize;

use crate::AppState;

mod html;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(admin_page))
        .route("/api/login", post(admin_login))
        .route("/api/stats", get(admin_stats))
        .route("/api/directory", get(directory))
        .route("/api/federation/servers", get(federation_servers).post(set_federation_server))
        .route("/api/timeline", get(timeline::status))
        .route("/api/timeline/covers", post(timeline::start_repair))
        .route("/api/timeline/visibility", post(timeline::set_visibility))
        .route("/api/friends/repair", post(repair_friendships))
        .route("/api/reports", get(list_reports))
        .route("/api/reports/{id}/review", post(review_report))
        .route("/api/reports/{id}/dismiss", post(dismiss_report))
        .route("/api/content/{content_type}/{id}", delete(delete_content))
        .route("/api/content/{content_type}/{id}/preview", get(preview_content))
        .route("/api/users/{id}/reset-keys", post(reset_keys))
        .route("/api/users/{id}/ban", post(ban_user))
}

async fn admin_page(State(state): State<Arc<AppState>>) -> Html<String> {
    let page = html::ADMIN_HTML.replace("{{ADMIN_PATH}}", &state.config.admin_path);
    Html(page)
}

#[derive(Deserialize)]
struct LoginReq { password: String }

async fn admin_login(
    State(state): State<Arc<AppState>>,
    Json(body): Json<LoginReq>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    if body.password != state.config.admin_password {
        return Err((axum::http::StatusCode::UNAUTHORIZED, Json(serde_json::json!({"error":"Invalid password"}))));
    }
    // Simple token: hash of password + timestamp (good enough for admin panel)
    let ts = chrono::Utc::now().timestamp();
    let raw = format!("{}:{}:{}", state.config.admin_password, state.config.jwt_secret, ts);
    let hash = format!("{:x}", sha2::Sha256::digest(raw.as_bytes()));
    let token = format!("{}:{}", ts, hash);
    Ok(Json(serde_json::json!({"ok":true,"token":token})))
}

use sha2::Digest;

fn verify_admin_token(token: &str, state: &AppState) -> bool {
    let parts: Vec<&str> = token.splitn(2, ':').collect();
    if parts.len() != 2 { return false; }
    let ts: i64 = parts[0].parse().unwrap_or(0);
    // Token valid for 24h
    if chrono::Utc::now().timestamp() - ts > 86400 { return false; }
    let raw = format!("{}:{}:{}", state.config.admin_password, state.config.jwt_secret, ts);
    let expected = format!("{:x}", sha2::Sha256::digest(raw.as_bytes()));
    parts[1] == expected
}

fn extract_admin_token(headers: &axum::http::HeaderMap) -> Option<String> {
    headers.get("authorization")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim_start_matches("Bearer ").to_string())
}

macro_rules! require_admin {
    ($headers:expr, $state:expr) => {
        match extract_admin_token(&$headers) {
            Some(t) if verify_admin_token(&t, &$state) => {},
            _ => return Err((axum::http::StatusCode::UNAUTHORIZED, Json(serde_json::json!({"error":"Unauthorized"})))),
        }
    };
}

mod timeline;

#[derive(Deserialize)]
struct ResetKeys { username: String }

async fn reset_keys(
    State(state): State<Arc<AppState>>,
    headers: axum::http::HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<ResetKeys>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    require_admin!(headers, state);
    super::key_repair::reset(&state, &id, &body.username).await?;
    Ok(Json(serde_json::json!({"ok":true})))
}

async fn admin_stats(
    State(state): State<Arc<AppState>>,
    headers: axum::http::HeaderMap,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    require_admin!(headers, state);
    let users: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users").fetch_one(&state.db).await
        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error":e.to_string()}))))?;
    let reports_pending: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM reports WHERE status='pending'").fetch_one(&state.db).await.unwrap_or((0,));
    let reports_total: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM reports").fetch_one(&state.db).await.unwrap_or((0,));
    let blocks: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM user_blocks").fetch_one(&state.db).await.unwrap_or((0,));
    Ok(Json(serde_json::json!({
        "users": users.0, "reports_pending": reports_pending.0,
        "reports_total": reports_total.0, "blocks": blocks.0,
    })))
}

type AdminError = (axum::http::StatusCode, Json<serde_json::Value>);

fn admin_database_error(error: sqlx::Error) -> AdminError {
    tracing::error!(%error, "Admin database operation failed");
    (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error":"database_error"})))
}

async fn federation_servers(
    State(state): State<Arc<AppState>>,
    headers: axum::http::HeaderMap,
) -> Result<Json<serde_json::Value>, AdminError> {
    require_admin!(headers, state);
    let servers = super::federation::timeline_servers(&state).await.map_err(admin_database_error)?;
    Ok(Json(serde_json::json!(servers)))
}

#[derive(Deserialize)]
struct FederationServer {
    domain: String,
    enabled: bool,
}

async fn set_federation_server(
    State(state): State<Arc<AppState>>,
    headers: axum::http::HeaderMap,
    Json(server): Json<FederationServer>,
) -> Result<Json<serde_json::Value>, AdminError> {
    require_admin!(headers, state);
    let input = server.domain.trim().to_ascii_lowercase();
    let domain = input.strip_prefix("https://").unwrap_or(&input);
    let domain = domain.strip_suffix('/').unwrap_or(domain);
    if !super::federation::valid_domain(domain) || state.federation.domain.as_deref() == Some(domain) {
        return Err((axum::http::StatusCode::BAD_REQUEST, Json(serde_json::json!({"error":"invalid_domain"}))));
    }
    sqlx::query("INSERT INTO federation_timeline_servers (domain, enabled) VALUES (?, ?)
                 ON DUPLICATE KEY UPDATE enabled = VALUES(enabled)")
        .bind(domain).bind(server.enabled).execute(&state.db).await.map_err(admin_database_error)?;
    Ok(Json(serde_json::json!({"ok": true})))
}

#[derive(Deserialize)]
struct DirectoryPage {
    offset: Option<u64>,
}

async fn directory(
    State(state): State<Arc<AppState>>,
    headers: axum::http::HeaderMap,
    Query(page): Query<DirectoryPage>,
) -> Result<Json<serde_json::Value>, AdminError> {
    require_admin!(headers, state);
    let offset = page.offset.unwrap_or_default();
    let users: Vec<(String, String, chrono::NaiveDateTime, Option<chrono::NaiveDateTime>, i64)> = sqlx::query_as(
        "SELECT id, username, created_at, last_online_at, CAST(key_reset_id IS NOT NULL AND ik_pub='' AS SIGNED) FROM users ORDER BY created_at DESC, id LIMIT 50 OFFSET ?"
    ).bind(offset).fetch_all(&state.db).await.map_err(admin_database_error)?;
    let groups: Vec<(String, i64)> = sqlx::query_as(
        "SELECT g.name, COUNT(m.user_id) FROM `groups` g LEFT JOIN group_roster m ON m.group_id = g.id
         GROUP BY g.id, g.name ORDER BY g.name, g.id LIMIT 50 OFFSET ?"
    ).bind(offset).fetch_all(&state.db).await.map_err(admin_database_error)?;
    let (group_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM `groups`")
        .fetch_one(&state.db).await.map_err(admin_database_error)?;
    Ok(Json(serde_json::json!({
        "users": users.iter().map(|(id, username, created, last_online, pending)| serde_json::json!({
            "id": id, "username": username, "created_at": created.and_utc().timestamp_millis(),
            "reset_pending": *pending != 0, "last_online_at": last_online.map(|time| time.and_utc().timestamp_millis())
        })).collect::<Vec<_>>(),
        "groups": groups.iter().map(|(name, count)| serde_json::json!({
            "name": name, "member_count": count
        })).collect::<Vec<_>>(),
        "group_count": group_count,
        "has_next": users.len() == 50 || groups.len() == 50
    })))
}

#[derive(Deserialize)]
struct RepairFriends {
    user_id: Option<String>,
}

async fn repair_friendships(
    State(state): State<Arc<AppState>>,
    headers: axum::http::HeaderMap,
    Json(request): Json<RepairFriends>,
) -> Result<Json<serde_json::Value>, AdminError> {
    require_admin!(headers, state);
    let user_id = request.user_id.as_deref();
    let candidates: Vec<(String, String)> = sqlx::query_as(
        "SELECT source.user_id, source.friend_id FROM friends source
         LEFT JOIN friends reciprocal ON reciprocal.user_id = source.friend_id AND reciprocal.friend_id = source.user_id
         WHERE source.status = 'accepted' AND reciprocal.id IS NULL
         AND (? IS NULL OR source.user_id = ? OR source.friend_id = ?)"
    ).bind(user_id).bind(user_id).bind(user_id)
        .fetch_all(&state.db).await.map_err(admin_database_error)?;

    let mut repaired = 0;
    for (user, friend) in candidates {
        let (mut tx, users_exist) = super::friends::lock_friendship(&state.db, &user, &friend).await?;
        if !users_exist {
            continue;
        }
        let result = sqlx::query(include_str!("../../db/repair_friendships.sql"))
            .bind(&user).bind(&friend).execute(&mut *tx).await.map_err(admin_database_error)?;
        tx.commit().await.map_err(admin_database_error)?;
        if result.rows_affected() > 0 {
            repaired += result.rows_affected();
            super::friends::notify_friendship_changed(&state, &user, &friend);
        }
    }
    tracing::info!(?user_id, repaired, "Admin completed friendship repair");
    Ok(Json(serde_json::json!({"repaired": repaired})))
}

#[derive(Deserialize)]
struct ReportFilter { status: Option<String> }

async fn list_reports(
    State(state): State<Arc<AppState>>,
    headers: axum::http::HeaderMap,
    Query(filter): Query<ReportFilter>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    require_admin!(headers, state);
    let status = filter.status.unwrap_or_else(|| "all".to_string());
    let rows: Vec<(u64, String, String, String, String, Option<String>, String, chrono::NaiveDateTime)> = if status == "all" {
        sqlx::query_as(
            "SELECT r.id, r.reporter_id, r.target_type, r.target_id, r.reason, r.detail, r.status, r.created_at FROM reports r ORDER BY r.created_at DESC LIMIT 200"
        ).fetch_all(&state.db).await.unwrap_or_default()
    } else {
        sqlx::query_as(
            "SELECT r.id, r.reporter_id, r.target_type, r.target_id, r.reason, r.detail, r.status, r.created_at FROM reports r WHERE r.status = ? ORDER BY r.created_at DESC LIMIT 200"
        ).bind(&status).fetch_all(&state.db).await.unwrap_or_default()
    };
    let list: Vec<serde_json::Value> = rows.iter().map(|(id,reporter,tt,tid,reason,detail,status,ts)| {
        serde_json::json!({"id":id,"reporter_id":reporter,"target_type":tt,"target_id":tid,"reason":reason,"detail":detail,"status":status,"created_at":ts.and_utc().timestamp_millis()})
    }).collect();
    Ok(Json(serde_json::json!(list)))
}

async fn review_report(
    State(state): State<Arc<AppState>>,
    headers: axum::http::HeaderMap,
    Path(id): Path<u64>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    require_admin!(headers, state);
    sqlx::query("UPDATE reports SET status='reviewed' WHERE id=?").bind(id).execute(&state.db).await.ok();
    tracing::info!("✅ Admin reviewed report #{}", id);
    Ok(Json(serde_json::json!({"ok":true})))
}

async fn dismiss_report(
    State(state): State<Arc<AppState>>,
    headers: axum::http::HeaderMap,
    Path(id): Path<u64>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    require_admin!(headers, state);
    sqlx::query("UPDATE reports SET status='dismissed' WHERE id=?").bind(id).execute(&state.db).await.ok();
    tracing::info!("❌ Admin dismissed report #{}", id);
    Ok(Json(serde_json::json!({"ok":true})))
}

async fn delete_content(
    State(state): State<Arc<AppState>>,
    headers: axum::http::HeaderMap,
    Path((content_type, id)): Path<(String, String)>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    require_admin!(headers, state);
    match content_type.as_str() {
        "moment" => {
            sqlx::query("DELETE FROM moments WHERE id=?").bind(&id).execute(&state.db).await.ok();
            tracing::info!("🗑️ Admin deleted moment #{}", id);
        }
        "timeline_post" => {
            sqlx::query("DELETE FROM timeline_posts WHERE id=?").bind(&id).execute(&state.db).await.ok();
            tracing::info!("🗑️ Admin deleted timeline post #{}", id);
        }
        _ => return Err((axum::http::StatusCode::BAD_REQUEST, Json(serde_json::json!({"error":"Invalid content type"})))),
    }
    Ok(Json(serde_json::json!({"ok":true})))
}

async fn preview_content(
    State(state): State<Arc<AppState>>,
    headers: axum::http::HeaderMap,
    Path((content_type, id)): Path<(String, String)>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    require_admin!(headers, state);
    match content_type.as_str() {
        "moment" => {
            let row: Option<(u64, String, String, String, chrono::NaiveDateTime, String, String, Option<String>)> = sqlx::query_as(
                "SELECT m.id, m.user_id, m.text_content, m.visibility, m.created_at, u.nickname, u.username, u.avatar
                 FROM moments m JOIN users u ON u.id = m.user_id WHERE m.id = ?"
            ).bind(&id).fetch_optional(&state.db).await.unwrap_or(None);
            let (mid, user_id, text, vis, created_at, nickname, username, avatar) = row
                .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(serde_json::json!({"error":"Moment not found"}))))?;
            let images: Vec<(String,)> = sqlx::query_as(
                "SELECT url FROM moment_images WHERE moment_id = ? ORDER BY sort_order"
            ).bind(mid).fetch_all(&state.db).await.unwrap_or_default();
            let videos: Vec<(String, Option<String>, u16)> = sqlx::query_as(
                "SELECT url, thumbnail, duration FROM moment_videos WHERE moment_id = ?"
            ).bind(mid).fetch_all(&state.db).await.unwrap_or_default();
            Ok(Json(serde_json::json!({
                "type": "moment", "id": mid, "user_id": user_id,
                "text_content": text, "visibility": vis,
                "created_at": created_at.and_utc().timestamp_millis(),
                "user": { "nickname": nickname, "username": username, "avatar": avatar },
                "images": images.iter().map(|(u,)| u.clone()).collect::<Vec<_>>(),
                "videos": videos.iter().map(|(u,t,d)| serde_json::json!({"url":u,"thumbnail":t,"duration":d})).collect::<Vec<_>>(),
            })))
        }
        "timeline_post" => {
            let row: Option<(u64, String, String, i8, chrono::NaiveDateTime, String, Option<String>)> = sqlx::query_as(
                "SELECT p.id, p.user_id, p.text_content, p.is_anonymous, p.created_at, u.nickname, u.avatar
                 FROM timeline_posts p JOIN users u ON u.id = p.user_id WHERE p.id = ?"
            ).bind(&id).fetch_optional(&state.db).await.unwrap_or(None);
            let (pid, user_id, text, is_anon, created_at, nickname, avatar) = row
                .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(serde_json::json!({"error":"Post not found"}))))?;
            let media: Vec<(String, String, Option<String>, u16)> = sqlx::query_as(
                "SELECT url, media_type, thumbnail, duration FROM timeline_media WHERE post_id = ? ORDER BY sort_order"
            ).bind(pid).fetch_all(&state.db).await.unwrap_or_default();
            Ok(Json(serde_json::json!({
                "type": "timeline_post", "id": pid, "user_id": user_id,
                "text_content": text, "is_anonymous": is_anon == 1,
                "created_at": created_at.and_utc().timestamp_millis(),
                "user": { "nickname": if is_anon == 1 { "Anonymous".to_string() } else { nickname }, "avatar": if is_anon == 1 { None } else { avatar } },
                "media": media.iter().map(|(u,m,t,d)| serde_json::json!({"url":u,"media_type":m,"thumbnail":t,"duration":d})).collect::<Vec<_>>(),
            })))
        }
        "user" => {
            let row: Option<(String, String, String, Option<String>, chrono::NaiveDateTime)> = sqlx::query_as(
                "SELECT id, username, nickname, avatar, created_at FROM users WHERE id = ?"
            ).bind(&id).fetch_optional(&state.db).await.unwrap_or(None);
            let (uid, username, nickname, avatar, created_at) = row
                .ok_or_else(|| (axum::http::StatusCode::NOT_FOUND, Json(serde_json::json!({"error":"User not found"}))))?;
            Ok(Json(serde_json::json!({
                "type": "user", "id": uid, "user_id": uid,
                "user": { "nickname": nickname, "username": username, "avatar": avatar },
                "created_at": created_at.and_utc().timestamp_millis(),
            })))
        }
        _ => Err((axum::http::StatusCode::BAD_REQUEST, Json(serde_json::json!({"error":"Invalid content type"})))),
    }
}

async fn ban_user(
    State(state): State<Arc<AppState>>,
    headers: axum::http::HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    require_admin!(headers, state);
    // Check user exists
    let exists: Option<(String,)> = sqlx::query_as("SELECT id FROM users WHERE id=?")
        .bind(&id).fetch_optional(&state.db).await.ok().flatten();
    if exists.is_none() {
        return Err((axum::http::StatusCode::NOT_FOUND, Json(serde_json::json!({"error":"User not found"}))));
    }
    // Delete user's messages
    sqlx::query("DELETE FROM messages WHERE from_id=? OR (to_id=? AND type='private')").bind(&id).bind(&id).execute(&state.db).await.ok();
    // Delete user's groups
    sqlx::query("DELETE FROM `groups` WHERE owner_id=?").bind(&id).execute(&state.db).await.ok();
    // Delete user (CASCADE handles the rest)
    sqlx::query("DELETE FROM users WHERE id=?").bind(&id).execute(&state.db).await
        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error":e.to_string()}))))?;
    // Disconnect WS
    state.ws_clients.send_to_user(&id, serde_json::json!({"type":"account_deleted"}));
    // Clean Redis
    if let Ok(mut conn) = state.redis.get().await {
        let _: Result<(), _> = deadpool_redis::redis::cmd("DEL")
            .arg(format!("online:{}", id)).arg(format!("heartbeat:{}", id))
            .query_async(&mut *conn).await;
    }
    tracing::info!("🚫 Admin BANNED user {}", id);
    Ok(Json(serde_json::json!({"ok":true})))
}
