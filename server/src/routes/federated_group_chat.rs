use std::sync::Arc;

use axum::{
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{HeaderMap, StatusCode},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use super::{federated_groups::valid_access_key, federation::peer_client, groups, messages};
use crate::{auth::middleware::AuthUser, AppState};

type ApiResult = Result<Json<Value>, (StatusCode, Json<Value>)>;

fn error(status: StatusCode, message: &str) -> (StatusCode, Json<Value>) {
    (status, Json(json!({"error":message})))
}
fn db_error(err: sqlx::Error) -> (StatusCode, Json<Value>) {
    tracing::error!(%err, "Federated group operation failed");
    error(StatusCode::INTERNAL_SERVER_ERROR, "Group operation failed")
}

pub fn inbound() -> Router<Arc<AppState>> {
    Router::new()
        .route("/{group}/{operation}", get(relay_get).post(relay_post))
        .layer(DefaultBodyLimit::max(24_000_000))
}

pub(super) struct RemoteBinding {
    host: String,
    access_key: String,
}

pub(super) async fn remote_binding(
    state: &AppState,
    user: &str,
    group: &str,
) -> Result<Option<RemoteBinding>, (StatusCode, Json<Value>)> {
    let binding: Option<(String,String)> = sqlx::query_as(
        "SELECT CONVERT(i.host_domain USING utf8mb4), CONVERT(i.access_key USING utf8mb4)
         FROM federated_group_invites i JOIN federation_timeline_servers p ON p.domain=i.host_domain AND p.enabled=1
         WHERE i.group_id=? AND i.local_id=? AND i.direction='incoming' AND i.status='accepted' AND i.access_key IS NOT NULL
         AND NOT EXISTS (SELECT 1 FROM `groups` g WHERE g.id=?)
         ORDER BY i.expires_at DESC LIMIT 1"
    ).bind(group).bind(user).bind(group).fetch_optional(&state.db).await.map_err(db_error)?;
    Ok(binding.map(|(host, access_key)| RemoteBinding { host, access_key }))
}

pub(super) async fn forward(
    _state: &AppState,
    remote: RemoteBinding,
    group: &str,
    op: &str,
    payload: Option<Value>,
    query: &[(&str, String)],
) -> ApiResult {
    let group =
        Uuid::parse_str(group).map_err(|_| error(StatusCode::BAD_REQUEST, "Invalid group"))?;
    let client = peer_client(&remote.host)
        .await
        .map_err(|status| error(status, "Group server unavailable"))?;
    let url = format!("https://{}/federation/v1/groups/{group}/{op}", remote.host);
    let request = match payload {
        Some(body) => client.post(url).json(&body),
        None => client.get(url),
    };
    let mut response = request
        .query(query)
        .bearer_auth(remote.access_key)
        .send()
        .await
        .map_err(|_| error(StatusCode::BAD_GATEWAY, "Group server unavailable"))?;
    let status = response.status();
    let mut payload = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| error(StatusCode::BAD_GATEWAY, "Group server unavailable"))?
    {
        if payload.len() + chunk.len() > 24_000_000 {
            return Err(error(StatusCode::BAD_GATEWAY, "Group response too large"));
        }
        payload.extend(chunk);
    }
    if !status.is_success() {
        return Err((
            status,
            Json(
                serde_json::from_slice(&payload)
                    .unwrap_or_else(|_| json!({"error":"Group operation failed"})),
            ),
        ));
    }
    serde_json::from_slice(&payload)
        .map(Json)
        .map_err(|_| error(StatusCode::BAD_GATEWAY, "Invalid group response"))
}

async fn foreign_actor(
    state: &AppState,
    group: &str,
    headers: &HeaderMap,
) -> Result<String, (StatusCode, Json<Value>)> {
    let token = headers
        .get("authorization")
        .and_then(|x| x.to_str().ok())
        .and_then(|x| x.strip_prefix("Bearer "))
        .filter(|x| valid_access_key(x))
        .ok_or_else(|| error(StatusCode::UNAUTHORIZED, "Invalid group authorization"))?;
    sqlx::query_scalar(
        "SELECT CONVERT(i.invite_id USING utf8mb4)
         FROM federated_group_invites i JOIN federation_timeline_servers s ON s.domain=i.peer_domain AND s.enabled=1
         WHERE i.group_id=? AND i.access_key=? AND i.direction='outgoing' AND i.status='accepted'
         AND i.joined_epoch IS NOT NULL",
    ).bind(group).bind(token).fetch_optional(&state.db).await.map_err(db_error)?
        .ok_or_else(||error(StatusCode::FORBIDDEN,"Not a group member"))
}

#[derive(Default, Deserialize)]
struct RelayQuery {
    actor: Option<Uuid>,
    before_seq: Option<u64>,
    after_seq: Option<u64>,
    limit: Option<i64>,
}

async fn relay_get(
    State(state): State<Arc<AppState>>,
    Path((group, operation)): Path<(Uuid, String)>,
    Query(query): Query<RelayQuery>,
    headers: HeaderMap,
) -> ApiResult {
    let group = group.to_string();
    let actor = foreign_actor(&state, &group, &headers).await?;
    match operation.as_str() {
        "detail" => groups::group_detail(&state, &group, &actor).await,
        "sender-keys" => groups::sender_keys(&state, &group, &actor).await,
        "history" => {
            messages::group_history(
                &state,
                &group,
                &actor,
                messages::PaginationQuery {
                    before: None,
                    before_seq: query.before_seq,
                    after_seq: query.after_seq,
                    limit: Some(query.limit.unwrap_or(50).min(1000)),
                },
            )
            .await
        }
        "identity" => {
            identity(
                &state,
                &group,
                &actor,
                query
                    .actor
                    .ok_or_else(|| error(StatusCode::BAD_REQUEST, "Invalid group actor"))?
                    .to_string()
                    .as_str(),
            )
            .await
        }
        _ => Err(error(StatusCode::NOT_FOUND, "Group operation not found")),
    }
}

async fn relay_post(
    State(state): State<Arc<AppState>>,
    Path((group, operation)): Path<(Uuid, String)>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> ApiResult {
    let group = group.to_string();
    let actor = foreign_actor(&state, &group, &headers).await?;
    match operation.as_str() {
        "sender-keys" => {
            groups::publish_sender_keys(
                &state,
                &group,
                &actor,
                serde_json::from_value(body)
                    .map_err(|_| error(StatusCode::BAD_REQUEST, "Invalid sender keys"))?,
            )
            .await
        }
        "send" => {
            store_group_message(
                &state,
                &group,
                &actor,
                serde_json::from_value(body)
                    .map_err(|_| error(StatusCode::BAD_REQUEST, "Invalid group message"))?,
            )
            .await
        }
        _ => Err(error(StatusCode::NOT_FOUND, "Group operation not found")),
    }
}

pub(super) async fn local_identity(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path((group, subject)): Path<(String, String)>,
) -> ApiResult {
    if let Some(remote) = remote_binding(&state, &user.0.id, &group).await? {
        return forward(
            &state,
            remote,
            &group,
            "identity",
            None,
            &[("actor", subject)],
        )
        .await;
    }
    identity(&state, &group, &user.0.id, &subject).await
}

async fn identity(state: &AppState, group: &str, actor: &str, subject: &str) -> ApiResult {
    groups::require_group_actor(&state.db, group, actor).await?;
    let keys: Option<(String,String,Option<String>)> = sqlx::query_as(
        "SELECT ik_pub,kem_pub,NULL FROM users WHERE id=?
         UNION ALL SELECT peer_ik,peer_sign,CONCAT(peer_username,'@',peer_domain) FROM federated_group_invites
         WHERE group_id=? AND invite_id=? AND direction='outgoing' AND joined_epoch IS NOT NULL LIMIT 1",
    ).bind(subject).bind(group).bind(subject).fetch_optional(&state.db).await.map_err(db_error)?;
    let (ik, sign, remote_handle) =
        keys.ok_or_else(|| error(StatusCode::NOT_FOUND, "Group identity not found"))?;
    Ok(Json(
        json!({"id":subject,"ik_pub":ik,"kem_pub":sign,"remote_handle":remote_handle}),
    ))
}

#[derive(Deserialize, Serialize)]
pub(crate) struct GroupMessage {
    client_msg_id: String,
    msg_type: String,
    ciphertext: String,
    header: String,
    nonce: String,
    sender_key_version: u32,
}

pub(super) async fn local_send(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(group): Path<String>,
    Json(body): Json<GroupMessage>,
) -> ApiResult {
    if let Some(remote) = remote_binding(&state, &user.0.id, &group).await? {
        let payload = serde_json::to_value(body)
            .map_err(|_| error(StatusCode::BAD_REQUEST, "Invalid group message"))?;
        return forward(&state, remote, &group, "send", Some(payload), &[]).await;
    }
    store_group_message(&state, &group, &user.0.id, body).await
}

pub(crate) async fn store_group_message(
    state: &AppState,
    group: &str,
    actor: &str,
    body: GroupMessage,
) -> ApiResult {
    let fail = |status: StatusCode, code: &str| (status, Json(json!({"error":code,"code":code})));
    let mut tx = state.db.begin().await.map_err(db_error)?;
    let epoch = groups::lock_epoch(&mut tx, group).await?;
    let existing: Option<(
        String,
        u64,
        String,
        Option<String>,
        String,
        Option<String>,
        Option<i64>,
    )> = sqlx::query_as(
        "SELECT id,server_seq,ciphertext,header,msg_type,nonce,sender_key_version FROM messages
         WHERE from_id=? AND to_id=? AND type='group' AND client_msg_id=?",
    )
    .bind(actor)
    .bind(group)
    .bind(&body.client_msg_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(db_error)?;
    if let Some((id, seq, ct, hdr, kind, nonce, key)) = existing {
        if ct == body.ciphertext
            && hdr.as_deref() == Some(&body.header)
            && kind == body.msg_type
            && nonce.as_deref() == Some(&body.nonce)
            && key == Some(i64::from(body.sender_key_version))
        {
            return Ok(Json(
                json!({"msg_id":id,"server_seq":seq,"client_msg_id":body.client_msg_id}),
            ));
        }
        return Err(fail(StatusCode::CONFLICT, "client_message_conflict"));
    }
    let roster: Option<(String, Option<String>)> =
        sqlx::query_as("SELECT nickname,avatar FROM group_roster WHERE group_id=? AND user_id=?")
            .bind(group)
            .bind(actor)
            .fetch_optional(&mut *tx)
            .await
            .map_err(db_error)?;
    let (nickname, avatar) =
        roster.ok_or_else(|| fail(StatusCode::FORBIDDEN, "not_group_member"))?;
    let published: Option<u32> = sqlx::query_scalar(
        "SELECT key_version FROM group_sender_keys WHERE group_id=? AND user_id=?",
    )
    .bind(group)
    .bind(actor)
    .fetch_optional(&mut *tx)
    .await
    .map_err(db_error)?;
    if body.sender_key_version != epoch || published != Some(epoch) {
        return Err((
            StatusCode::CONFLICT,
            Json(
                json!({"error":"group_epoch_expired","code":"group_epoch_expired","key_epoch":epoch}),
            ),
        ));
    }
    let signed: Option<Value> = body
        .header
        .strip_prefix("ppg1.")
        .and_then(|raw| serde_json::from_str(raw).ok());
    let valid = signed.is_some_and(|envelope| {
        let meta = &envelope["meta"];
        meta["group"] == group
            && meta["from"] == actor
            && meta["epoch"] == epoch
            && meta["id"] == body.client_msg_id
            && meta["type"] == body.msg_type
            && meta["nonce"] == body.nonce
            && envelope["signature"]
                .as_str()
                .is_some_and(|sig| !sig.is_empty())
    });
    if !valid
        || body.client_msg_id.is_empty()
        || body.client_msg_id.len() > 64
        || body.nonce.is_empty()
        || body.ciphertext.is_empty()
        || body.ciphertext.len() > 262_144
        || body.header.len() > 16_384
        || ![
            "text", "image", "file", "voice", "video", "sticker", "system",
        ]
        .contains(&body.msg_type.as_str())
    {
        return Err(fail(StatusCode::BAD_REQUEST, "group_signature_required"));
    }
    sqlx::query("SELECT id FROM message_sync_barrier WHERE id=1 FOR UPDATE")
        .fetch_one(&mut *tx)
        .await
        .map_err(db_error)?;
    let id = Uuid::new_v4().to_string();
    let result = sqlx::query(
        "INSERT INTO messages
         (id,type,from_id,to_id,ciphertext,header,msg_type,nonce,sender_key_version,client_msg_id)
         VALUES (?,'group',?,?,?,?,?,?,?,?)",
    )
    .bind(&id)
    .bind(actor)
    .bind(group)
    .bind(&body.ciphertext)
    .bind(&body.header)
    .bind(&body.msg_type)
    .bind(&body.nonce)
    .bind(epoch)
    .bind(&body.client_msg_id)
    .execute(&mut *tx)
    .await
    .map_err(db_error)?;
    let seq = result.last_insert_id();
    let members: Vec<(String, i8)> =
        sqlx::query_as("SELECT user_id,muted FROM group_members WHERE group_id=?")
            .bind(group)
            .fetch_all(&mut *tx)
            .await
            .map_err(db_error)?;
    tx.commit().await.map_err(db_error)?;
    let timestamp = chrono::Utc::now().timestamp_millis();
    let envelope = json!({"type":"message","id":id,"server_seq":seq,"from":actor,"client_msg_id":body.client_msg_id,
        "from_nickname":nickname,"from_avatar":avatar,"group_id":group,"msg_type":body.msg_type,
        "ciphertext":body.ciphertext,"header":body.header,"ts":timestamp,"nonce":body.nonce,"sender_key_version":epoch});
    let mut notifications = Vec::new();
    for (member, muted) in members {
        if member != actor {
            state.ws_clients.send_to_user(&member, envelope.clone());
            if muted == 0 {
                notifications.push(member);
            }
        }
    }
    crate::ws::server::queue_group_pushes(state, actor, notifications);
    Ok(Json(
        json!({"msg_id":id,"server_seq":seq,"client_msg_id":body.client_msg_id,"ts":timestamp}),
    ))
}
