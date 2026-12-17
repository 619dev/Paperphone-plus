use axum::{extract::State, routing::post, Json, Router};
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde::Deserialize;
use std::sync::Arc;

use crate::auth::middleware::AuthUser;
use crate::AppState;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/direct-token", post(create_direct_token))
        .route("/meeting-token", post(create_meeting_token))
}

// Version negotiation only. Clients must independently enforce encrypted tracks.
fn require_media_e2ee(
    version: u8,
) -> Result<(), (axum::http::StatusCode, Json<serde_json::Value>)> {
    if version != 1 {
        return Err((
            axum::http::StatusCode::UPGRADE_REQUIRED,
            Json(serde_json::json!({"error": "Media E2EE required"})),
        ));
    }
    Ok(())
}

#[derive(Deserialize)]
struct DirectTokenRequest {
    peer_id: String,
    call_id: String,
    #[serde(default)]
    media_e2ee: u8,
}

#[derive(Deserialize)]
struct MeetingTokenRequest {
    group_id: String,
    call_id: String,
    #[serde(default)]
    media_e2ee: u8,
}

pub(crate) async fn local_call_peer(
    db: &sqlx::MySqlPool,
    caller: &str,
    peer: &str,
) -> Result<bool, sqlx::Error> {
    let allowed: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM friends f
         JOIN users caller ON caller.id = f.user_id
         JOIN users peer ON peer.id = f.friend_id
         WHERE f.user_id = ? AND f.friend_id = ? AND f.status = 'accepted'
         AND NOT EXISTS (
             SELECT 1 FROM user_blocks b
             WHERE (b.user_id = caller.id AND b.blocked_id = peer.id)
                OR (b.user_id = peer.id AND b.blocked_id = caller.id)
         ) LIMIT 1",
    )
    .bind(caller)
    .bind(peer)
    .fetch_optional(db)
    .await?;
    Ok(caller != peer && allowed.is_some())
}

pub(crate) async fn local_group_call_recipients(
    db: &sqlx::MySqlPool,
    group: &str,
    caller: &str,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT member.user_id FROM group_members member
         JOIN users recipient ON recipient.id = member.user_id
         JOIN group_members sender ON sender.group_id = member.group_id AND sender.user_id = ?
         JOIN users caller ON caller.id = sender.user_id
         WHERE member.group_id = ? AND member.user_id <> sender.user_id",
    )
    .bind(caller)
    .bind(group)
    .fetch_all(db)
    .await
}

/// Mint a LiveKit token for a one-to-one call. Direct-call rooms are isolated
/// from group rooms, and only accepted friends can obtain a token.
async fn create_direct_token(
    State(state): State<Arc<AppState>>,
    auth: AuthUser,
    Json(body): Json<DirectTokenRequest>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    require_media_e2ee(body.media_e2ee)?;
    if body.peer_id == auth.0.id
        || body.call_id.len() > 96
        || !body.call_id.starts_with("dc_")
        || !body
            .call_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err((
            axum::http::StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Invalid direct call"})),
        ));
    }

    let allowed = local_call_peer(&state.db, &auth.0.id, &body.peer_id)
        .await
        .map_err(|_| {
            (
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Unable to validate friendship"})),
            )
        })?;
    if !allowed {
        return Err((
            axum::http::StatusCode::FORBIDDEN,
            Json(
                serde_json::json!({"error": "Direct calls are limited to accepted friends on this server"}),
            ),
        ));
    }

    let user: Option<(String, Option<String>)> =
        sqlx::query_as("SELECT nickname, avatar FROM users WHERE id = ?")
            .bind(&auth.0.id)
            .fetch_optional(&state.db)
            .await
            .map_err(|_| {
                (
                    axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({"error": "Unable to load caller identity"})),
                )
            })?;
    let (nickname, avatar) = user.ok_or_else(|| {
        (
            axum::http::StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({"error": "User not found"})),
        )
    })?;

    let url = state
        .config
        .livekit_url
        .as_deref()
        .filter(|v| !v.is_empty());
    let key = state
        .config
        .livekit_api_key
        .as_deref()
        .filter(|v| !v.is_empty());
    let secret = state
        .config
        .livekit_api_secret
        .as_deref()
        .filter(|v| !v.is_empty());
    let (url, key, secret) = match (url, key, secret) {
        (Some(url), Some(key), Some(secret)) => (url, key, secret),
        _ => {
            return Err((
                axum::http::StatusCode::SERVICE_UNAVAILABLE,
                Json(serde_json::json!({
                    "error": "LiveKit is not configured (LIVEKIT_URL/API_KEY/API_SECRET)"
                })),
            ))
        }
    };

    let now = chrono::Utc::now().timestamp() as usize;
    let mut pair = [&auth.0.id, &body.peer_id];
    pair.sort();
    let room = format!("e1_d_{}_{}_{}", pair[0], pair[1], body.call_id);
    let claims = serde_json::json!({
        "iss": key, "sub": auth.0.id, "nbf": now.saturating_sub(5), "exp": now + 60 * 60,
        "name": nickname,
        "metadata": serde_json::json!({
            "avatar": avatar, "directCall": true, "peerId": body.peer_id
        }).to_string(),
        "video": {
            "roomJoin": true, "room": room, "canPublish": true, "canSubscribe": true,
            "canPublishData": true
        }
    });
    let token = encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|_| {
        (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": "Unable to create direct-call token"})),
        )
    })?;

    Ok(Json(
        serde_json::json!({"url": url, "token": token, "room": room, "media_e2ee": 1, "peers": [body.peer_id]}),
    ))
}

/// Mint a short-lived LiveKit token only for a member of this group. The group
/// owner receives room-admin capability; all other moderation is still checked
/// by our signaling server before it is broadcast.
async fn create_meeting_token(
    State(state): State<Arc<AppState>>,
    auth: AuthUser,
    Json(body): Json<MeetingTokenRequest>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    require_media_e2ee(body.media_e2ee)?;
    if !body.call_id.starts_with("gc_")
        || body.call_id.len() > 96
        || !body
            .call_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err((
            axum::http::StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error":"Invalid meeting"})),
        ));
    }
    let membership: Option<(String, String, Option<String>)> = sqlx::query_as(
        "SELECT g.owner_id, u.nickname, u.avatar FROM group_members gm \
         JOIN `groups` g ON g.id = gm.group_id JOIN users u ON u.id = gm.user_id \
         WHERE gm.group_id = ? AND gm.user_id = ?",
    )
    .bind(&body.group_id)
    .bind(&auth.0.id)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| {
        (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error":"Unable to validate meeting membership"})),
        )
    })?;
    let (owner_id, nickname, avatar) = membership.ok_or_else(|| {
        (
            axum::http::StatusCode::FORBIDDEN,
            Json(serde_json::json!({"error":"You are not a member of this group"})),
        )
    })?;

    let url = state
        .config
        .livekit_url
        .as_deref()
        .filter(|v| !v.is_empty());
    let key = state
        .config
        .livekit_api_key
        .as_deref()
        .filter(|v| !v.is_empty());
    let secret = state
        .config
        .livekit_api_secret
        .as_deref()
        .filter(|v| !v.is_empty());
    let (url, key, secret) = match (url, key, secret) {
        (Some(url), Some(key), Some(secret)) => (url, key, secret),
        _ => {
            return Err((
                axum::http::StatusCode::SERVICE_UNAVAILABLE,
                Json(serde_json::json!({
                    "error":"Video meeting SFU is not configured (LIVEKIT_URL/API_KEY/API_SECRET)"
                })),
            ))
        }
    };

    let now = chrono::Utc::now().timestamp() as usize;
    let peers = local_group_call_recipients(&state.db, &body.group_id, &auth.0.id)
        .await
        .map_err(|_| {
            (
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error":"Unable to validate meeting membership"})),
            )
        })?;
    let room = format!("e1_g_{}_{}", body.group_id, body.call_id);
    let is_host = owner_id == auth.0.id;
    let claims = serde_json::json!({
        "iss": key, "sub": auth.0.id, "nbf": now.saturating_sub(5), "exp": now + 6 * 60 * 60,
        "name": nickname,
        "metadata": serde_json::json!({"avatar": avatar, "groupId": body.group_id, "host": is_host}).to_string(),
        "video": {
            "roomJoin": true, "room": room, "canPublish": true, "canSubscribe": true,
            "canPublishData": true, "roomAdmin": is_host
        }
    });
    let token = encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|_| {
        (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error":"Unable to create meeting token"})),
        )
    })?;
    Ok(Json(
        serde_json::json!({"url": url, "token": token, "room": room, "is_host": is_host, "max_participants": 100, "media_e2ee": 1, "peers": peers}),
    ))
}

#[test]
fn reject_legacy_call_tokens() {
    let direct: DirectTokenRequest =
        serde_json::from_str(r#"{"peer_id":"p","call_id":"dc_1"}"#).unwrap();
    let group: MeetingTokenRequest =
        serde_json::from_str(r#"{"group_id":"g","call_id":"gc_1"}"#).unwrap();
    assert!(require_media_e2ee(direct.media_e2ee).is_err());
    assert!(require_media_e2ee(group.media_e2ee).is_err());
    assert!(require_media_e2ee(1).is_ok());
    assert!(require_media_e2ee(2).is_err());
}
