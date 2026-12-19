use std::sync::Arc;
use axum::{Router, routing::post, extract::State, Json, http::HeaderMap};
use serde::{Deserialize, Serialize};
use argon2::{Argon2, PasswordHasher, PasswordVerifier, password_hash::{SaltString, rand_core::OsRng}};
use uuid::Uuid;
use rand::{RngCore, rngs::OsRng as RandOsRng};
use sha2::{Digest, Sha256};

use crate::AppState;
use crate::auth::jwt::{sign_token, sign_2fa_pending_token};
use crate::auth::middleware::AuthUser;

#[derive(Deserialize)]
pub struct RegisterReq {
    username: String,
    nickname: Option<String>,
    password: String,
    ik_pub: String,
    spk_pub: String,
    spk_sig: String,
    kem_pub: String,
    prekeys: Option<Vec<PrekeyItem>>,
}

#[derive(Deserialize)]
pub struct PrekeyItem {
    pub(super) key_id: i32,
    pub(super) opk_pub: String,
}

#[derive(Deserialize)]
pub struct LoginReq {
    key_repair: Option<super::key_repair::Bundle>,
    #[serde(default)]
    supports_key_repair: bool,
    username: String,
    password: String,
}

#[derive(Deserialize)]
struct RefreshReq { refresh_token: String }

fn new_refresh_token() -> (String, String) {
    let mut bytes = [0u8; 32];
    RandOsRng.fill_bytes(&mut bytes);
    let raw = hex::encode(bytes);
    let hash = hex::encode(Sha256::digest(raw.as_bytes()));
    (raw, hash)
}

pub async fn attach_refresh_token(state: &AppState, session_id: &str) -> String {
    let (raw, hash) = new_refresh_token();
    sqlx::query("UPDATE sessions SET refresh_token_hash = ?, refresh_expires_at = DATE_ADD(NOW(), INTERVAL 90 DAY) WHERE id = ?")
        .bind(hash).bind(session_id).execute(&state.db).await.ok();
    format!("{}.{}", session_id, raw)
}

pub(super) async fn create_login_session(
    state: &AppState,
    user_id: &str,
    username: &str,
    headers: &HeaderMap,
    password_reset_version: u32,
    repair: Option<&super::key_repair::Bundle>,
) -> Result<(String, String), (axum::http::StatusCode, Json<serde_json::Value>)> {
    let db_error = |error: sqlx::Error| {
        tracing::error!(%error, "Unable to create login session");
        (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": "Unable to create login session"})),
        )
    };
    let session_id = Uuid::new_v4().to_string();
    let (device_name, device_type, os, browser) = parse_user_agent(headers);
    let (raw, hash) = new_refresh_token();

    let mut tx = state.db.begin().await.map_err(db_error)?;
    let current_version: Option<u32> = sqlx::query_scalar(
        "SELECT password_reset_version FROM users WHERE id = ? FOR UPDATE"
    ).bind(user_id).fetch_optional(&mut *tx).await.map_err(db_error)?;
    if current_version != Some(password_reset_version) {
        return Err((axum::http::StatusCode::UNAUTHORIZED, Json(serde_json::json!({
            "error": "Invalid or expired credentials"
        }))));
    }
    let changes = super::key_repair::install(&mut tx,user_id,repair).await?;
    sqlx::query("UPDATE users SET last_login_at = NOW() WHERE id = ?")
        .bind(user_id).execute(&mut *tx).await.map_err(db_error)?;
    sqlx::query(
        "INSERT INTO sessions (id, user_id, device_name, device_type, os, browser, ip_address,
                               refresh_token_hash, refresh_expires_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, DATE_ADD(NOW(), INTERVAL 90 DAY))"
    )
    .bind(&session_id).bind(user_id).bind(device_name).bind(device_type).bind(os).bind(browser)
    .bind(extract_ip(headers)).bind(hash)
    .execute(&mut *tx).await.map_err(db_error)?;
    tx.commit().await.map_err(db_error)?;

    for (group,epoch) in changes { super::groups::notify_rotation(state,&group,epoch,None).await; }
    let token = sign_token(user_id, username, Some(&session_id), &state.config.jwt_secret);
    Ok((token, format!("{session_id}.{raw}")))
}

#[derive(Serialize)]
struct AuthResponse {
    token: String,
    user: UserInfo,
}

#[derive(Serialize)]
struct TwoFaResponse {
    requires_2fa: bool,
    login_token: String,
}

#[derive(Serialize)]
#[allow(dead_code)]
struct UserInfo {
    id: String,
    username: String,
    nickname: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    avatar: Option<String>,
}

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/reset-password", post(super::password_recovery::reset_password)
            .layer(axum::extract::DefaultBodyLimit::max(4096)))
        .route("/refresh", post(refresh))
        .route("/upgrade-session", post(upgrade_session))
}

async fn register(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<RegisterReq>,
) -> Result<(axum::http::StatusCode, Json<serde_json::Value>), (axum::http::StatusCode, Json<serde_json::Value>)> {
    if body.username.is_empty() || body.password.is_empty() || body.ik_pub.is_empty() || body.spk_pub.is_empty() || body.spk_sig.is_empty() || body.kem_pub.is_empty() {
        return Err((axum::http::StatusCode::BAD_REQUEST, Json(serde_json::json!({ "error": "Missing required fields" }))));
    }

    // Check existing
    let existing: Option<(String,)> = sqlx::query_as("SELECT id FROM users WHERE username = ?")
        .bind(&body.username)
        .fetch_optional(&state.db)
        .await
        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({ "error": e.to_string() }))))?;

    if existing.is_some() {
        return Err((axum::http::StatusCode::CONFLICT, Json(serde_json::json!({ "error": "Username already taken" }))));
    }

    // Hash password
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(body.password.as_bytes(), &salt)
        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({ "error": e.to_string() }))))?
        .to_string();

    let id = Uuid::new_v4().to_string();
    let nickname = body.nickname.unwrap_or_else(|| body.username.clone());

    sqlx::query(
        "INSERT INTO users (id, username, nickname, password, ik_pub, spk_pub, spk_sig, kem_pub, last_login_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, NOW())"
    )
    .bind(&id).bind(&body.username).bind(&nickname).bind(&hash)
    .bind(&body.ik_pub).bind(&body.spk_pub).bind(&body.spk_sig).bind(&body.kem_pub)
    .execute(&state.db).await
    .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({ "error": e.to_string() }))))?;

    // Upload prekeys
    if let Some(prekeys) = &body.prekeys {
        for pk in prekeys {
            sqlx::query("INSERT INTO prekeys (user_id, key_id, opk_pub) VALUES (?, ?, ?)")
                .bind(&id).bind(pk.key_id).bind(&pk.opk_pub)
                .execute(&state.db).await.ok();
        }
    }

    let (token, refresh_token) = create_login_session(&state, &id, &body.username, &headers, 0, None).await?;

    Ok((axum::http::StatusCode::CREATED, Json(serde_json::json!({
        "token": token, "refresh_token": refresh_token,
        "user": { "id": id, "username": body.username, "nickname": nickname }
    }))))
}

async fn login(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<LoginReq>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    if body.username.is_empty() || body.password.is_empty() {
        return Err((axum::http::StatusCode::BAD_REQUEST, Json(serde_json::json!({ "error": "Missing fields" }))));
    }

    let user: Option<(String, String, String, Option<String>, String, Option<String>, u32, Option<String>, String)> = sqlx::query_as(
        "SELECT id, username, nickname, avatar, password, ik_pub, password_reset_version, key_reset_id, kem_pub FROM users WHERE username = ?"
    )
    .bind(&body.username)
    .fetch_optional(&state.db).await
    .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({ "error": e.to_string() }))))?;

    let (id, username, nickname, avatar, pw_hash, ik_pub, password_reset_version, reset_id, kem_pub) = user
        .ok_or_else(|| (axum::http::StatusCode::UNAUTHORIZED, Json(serde_json::json!({ "error": "Invalid credentials" }))))?;

    // Verify password
    let parsed_hash = argon2::PasswordHash::new(&pw_hash)
        .map_err(|_| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({ "error": "Password hash error" }))))?;
    Argon2::default()
        .verify_password(body.password.as_bytes(), &parsed_hash)
        .map_err(|_| (axum::http::StatusCode::UNAUTHORIZED, Json(serde_json::json!({ "error": "Invalid credentials" }))))?;

    if let (Some(reset_id), None) = (reset_id, &body.key_repair) {
        if !body.supports_key_repair {
            return Err((axum::http::StatusCode::UPGRADE_REQUIRED,
                Json(serde_json::json!({"error":"Update the app to repair identity keys"}))));
        }
        // No session or key changes before the normal password/TOTP flow finishes.
        return Ok(Json(serde_json::json!({"key_challenge":{
            "id": id, "reset_id": reset_id, "ik_pub": ik_pub, "kem_pub": kem_pub
        }})));
    }
    // Check 2FA
    let totp_enabled: Option<(i8,)> = sqlx::query_as(
        "SELECT enabled FROM user_totp WHERE user_id = ? AND enabled = 1"
    )
    .bind(&id)
    .fetch_optional(&state.db).await
    .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({ "error": e.to_string() }))))?;

    if totp_enabled.is_some() {
        let login_token = sign_2fa_pending_token(&id, &username, password_reset_version, &state.config.jwt_secret);
        return Ok(Json(serde_json::json!({ "requires_2fa": true, "login_token": login_token })));
    }

    let (token, refresh_token) = create_login_session(&state, &id, &username, &headers, password_reset_version, body.key_repair.as_ref()).await?;
    let ik_pub = body.key_repair.map(|b| b.ik_pub).or(ik_pub);

    Ok(Json(serde_json::json!({
        "token": token, "refresh_token": refresh_token,
        "user": { "id": id, "username": username, "nickname": nickname, "avatar": avatar, "ik_pub": ik_pub }
    })))
}

async fn refresh(
    State(state): State<Arc<AppState>>,
    Json(body): Json<RefreshReq>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let (session_id, raw) = body.refresh_token.split_once('.').ok_or_else(|| (
        axum::http::StatusCode::UNAUTHORIZED,
        Json(serde_json::json!({"error":"Invalid refresh token","code":"session_revoked","logout":true}))
    ))?;
    let supplied_hash = hex::encode(Sha256::digest(raw.as_bytes()));
    let row: Option<(String, String, String)> = sqlx::query_as(
        "SELECT s.user_id, u.username, s.refresh_token_hash FROM sessions s JOIN users u ON u.id=s.user_id WHERE s.id=? AND s.revoked=0 AND s.refresh_expires_at > NOW()"
    ).bind(session_id).fetch_optional(&state.db).await.ok().flatten();
    let (user_id, username, _) = row.filter(|r| r.2 == supplied_hash).ok_or_else(|| (
        axum::http::StatusCode::UNAUTHORIZED,
        Json(serde_json::json!({"error":"Session expired or revoked","code":"session_revoked","logout":true}))
    ))?;

    // Keep the device token stable across tabs/processes. Session revocation is
    // the kill switch; rotating here would make simultaneous refreshes race and
    // randomly sign one client out.
    let refresh_token = body.refresh_token.clone();
    let token = sign_token(&user_id, &username, Some(session_id), &state.config.jwt_secret);
    sqlx::query("UPDATE sessions SET last_active=NOW(),refresh_expires_at=DATE_ADD(NOW(),INTERVAL 90 DAY) WHERE id=?").bind(session_id).execute(&state.db).await.ok();
    Ok(Json(serde_json::json!({"token":token,"refresh_token":refresh_token})))
}

async fn upgrade_session(
    State(state): State<Arc<AppState>>, auth: AuthUser,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let session_id = auth.0.session_id.ok_or_else(|| (
        axum::http::StatusCode::UNAUTHORIZED,
        Json(serde_json::json!({"error":"No device session","code":"session_revoked","logout":true}))
    ))?;
    let refresh_token = attach_refresh_token(&state, &session_id).await;
    Ok(Json(serde_json::json!({"refresh_token":refresh_token})))
}

/// Parse User-Agent header into (device_name, device_type, os, browser)
pub fn parse_user_agent(headers: &HeaderMap) -> (Option<String>, Option<String>, Option<String>, Option<String>) {
    let ua = headers.get("user-agent").and_then(|v| v.to_str().ok()).unwrap_or("");

    let browser = if ua.contains("Firefox") {
        Some("Firefox".to_string())
    } else if ua.contains("Edg/") {
        Some("Edge".to_string())
    } else if ua.contains("Chrome") {
        Some("Chrome".to_string())
    } else if ua.contains("Safari") {
        Some("Safari".to_string())
    } else if !ua.is_empty() {
        Some(ua.chars().take(64).collect())
    } else {
        None
    };

    let os = if ua.contains("Windows") {
        Some("Windows".to_string())
    } else if ua.contains("Mac OS X") || ua.contains("Macintosh") {
        Some("macOS".to_string())
    } else if ua.contains("iPhone") || ua.contains("iPad") {
        Some("iOS".to_string())
    } else if ua.contains("Android") {
        Some("Android".to_string())
    } else if ua.contains("Linux") {
        Some("Linux".to_string())
    } else {
        None
    };

    let device_type = if ua.contains("Mobile") || ua.contains("iPhone") || ua.contains("Android") {
        Some("mobile".to_string())
    } else {
        Some("desktop".to_string())
    };

    let device_name = match (browser.as_deref(), os.as_deref()) {
        (Some(b), Some(o)) => Some(format!("{} on {}", b, o)),
        (Some(b), None) => Some(b.to_string()),
        _ => None,
    };

    (device_name, device_type, os, browser)
}

/// Extract client IP from X-Forwarded-For or X-Real-IP headers
pub fn extract_ip(headers: &HeaderMap) -> Option<String> {
    headers.get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.split(',').next().unwrap_or("").trim().to_string())
        .filter(|v| !v.is_empty())
        .or_else(|| {
            headers.get("x-real-ip")
                .and_then(|v| v.to_str().ok())
                .map(|v| v.to_string())
        })
}

// Tokens predating device sessions cannot be revoked via the sessions table.
pub(crate) async fn allow_legacy_token(state: &AppState, id: &str) -> bool {
    matches!(sqlx::query_scalar::<_, Option<String>>("SELECT key_reset_id FROM users WHERE id=?")
        .bind(id).fetch_one(&state.db).await, Ok(None))
}
