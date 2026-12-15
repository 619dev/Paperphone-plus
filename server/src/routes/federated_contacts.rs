use std::{sync::Arc, time::Duration};

use axum::{
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{header, StatusCode},
    routing::{delete, get, post},
    Json, Router,
};
use rand::{rngs::OsRng, RngCore};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{MySql, Transaction};
use uuid::Uuid;

use super::federation::{database_error, discover_user, peer_client, peer_json, valid_domain};
use crate::{auth::middleware::AuthUser, AppState};

type ApiResult = Result<Json<Value>, StatusCode>;

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Action {
    Request,
    Accept,
    Text,
    Signal,
    Profile,
    GroupInvite,
    GroupAccept,
    GroupCancel,
    GroupQrJoin,
    GroupQrReady,
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct Event {
    pub(super) action: Action,
    pub(super) request_id: Uuid,
    pub(super) from: Uuid,
    pub(super) username: String,
    pub(super) to: Uuid,
    pub(super) destination: String,
    pub(super) message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) encrypted: Option<EncryptedText>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) group: Option<super::federated_groups::GroupInvite>,
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct EncryptedText {
    id: Uuid,
    ciphertext: String,
    header: String,
}

#[derive(Deserialize)]
struct OutgoingText {
    #[serde(flatten)]
    recipient: EncryptedText,
    self_ciphertext: String,
    self_header: String,
}

#[derive(Deserialize, Serialize)]
struct Notice {
    origin: String,
    proof: String,
}

#[derive(Deserialize)]
struct NewRequest {
    id: String,
    username: String,
    domain: String,
    message: Option<String>,
}

pub fn api() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(list))
        .route("/request", post(request))
        .route("/{domain}/{id}/accept", post(accept))
        .route("/{domain}/{id}", delete(remove))
        .route("/{domain}/{id}/identity", get(chat_identity))
        .route("/{domain}/{id}/profile", get(profile).put(save_remark))
        .route("/{domain}/{id}/signal", post(send_signal))
        .route(
            "/{domain}/{id}/messages",
            get(history)
                .post(send_text)
                .layer(DefaultBodyLimit::max(80_000)),
        )
}

pub fn inbound() -> Router<Arc<AppState>> {
    Router::new()
        .route("/notice", post(receive))
        .route("/proof", post(prove))
        .layer(DefaultBodyLimit::max(8_192))
}

pub(super) async fn enabled(db: &sqlx::MySqlPool, domain: &str) -> Result<bool, StatusCode> {
    if !valid_domain(domain) {
        return Ok(false);
    }
    let allowed: Option<bool> =
        sqlx::query_scalar("SELECT enabled FROM federation_timeline_servers WHERE domain = ?")
            .bind(domain)
            .fetch_optional(db)
            .await
            .map_err(database_error)?;
    Ok(allowed == Some(true))
}

pub(super) async fn lock_local_user(
    tx: &mut Transaction<'_, MySql>,
    user: &str,
) -> Result<String, StatusCode> {
    sqlx::query_scalar("SELECT username FROM users WHERE id = ? FOR UPDATE")
        .bind(user)
        .fetch_optional(&mut **tx)
        .await
        .map_err(database_error)?
        .ok_or(StatusCode::NOT_FOUND)
}

pub(super) async fn store_event(
    tx: &mut Transaction<'_, MySql>,
    local_id: &str,
    event: &Event,
) -> Result<(), StatusCode> {
    prepare_event(tx, local_id, event).await.map(|_| ())
}

async fn prepare_event(
    tx: &mut Transaction<'_, MySql>,
    local_id: &str,
    event: &Event,
) -> Result<String, StatusCode> {
    let mut random = [0u8; 32];
    OsRng.fill_bytes(&mut random);
    let proof = hex::encode(random);
    let typing = matches!(event.action, Action::Signal)
        && matches!(
            serde_json::from_str::<Signal>(event.message.as_deref().unwrap_or("")),
            Ok(Signal::Typing)
        );
    // Profile requests are synchronous and must never enter the retry queue.
    let direct = matches!(event.action, Action::Profile);
    let lifetime = if direct {
        60
    } else if typing {
        10
    } else {
        604_800
    };
    let payload = serde_json::to_string(event).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    sqlx::query("INSERT INTO federated_contact_outbox (proof, request_id, local_id, peer_domain, payload, delivered, expires_at)
                 VALUES (?, ?, ?, ?, ?, ?, UTC_TIMESTAMP() + INTERVAL ? SECOND)")
        .bind(&proof).bind(event.request_id.to_string()).bind(local_id).bind(&event.destination)
        .bind(payload).bind(direct).bind(lifetime)
        .execute(&mut **tx).await.map_err(database_error)?;
    Ok(proof)
}

async fn request(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Json(body): Json<NewRequest>,
) -> ApiResult {
    let home = state
        .federation
        .domain
        .as_deref()
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    if home == body.domain
        || body
            .message
            .as_ref()
            .is_some_and(|text| text.chars().count() > 512)
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    let profile = discover_user(&state, &body.username, &body.domain)
        .await?
        .ok_or(StatusCode::NOT_FOUND)?;
    if profile["id"].as_str() != Some(body.id.as_str()) {
        return Err(StatusCode::CONFLICT);
    }
    let peer_id = profile["id"]
        .as_str()
        .and_then(|id| id.split_once('@'))
        .and_then(|(id, _)| Uuid::parse_str(id).ok())
        .ok_or(StatusCode::BAD_GATEWAY)?;
    let local_id = Uuid::parse_str(&user.0.id).map_err(|_| StatusCode::UNAUTHORIZED)?;
    let mut tx = state.db.begin().await.map_err(database_error)?;
    let username = lock_local_user(&mut tx, &user.0.id).await?;
    let existing: Option<String> = sqlx::query_scalar(
        "SELECT status FROM federated_contacts WHERE local_id = ? AND peer_domain = ? AND peer_id = ?
         AND (status = 'accepted' OR (status = 'pending' AND created_at >= UTC_TIMESTAMP() - INTERVAL 7 DAY))
         ORDER BY status = 'accepted' DESC LIMIT 1",
    ).bind(&user.0.id).bind(&body.domain).bind(peer_id.to_string())
        .fetch_optional(&mut *tx).await.map_err(database_error)?;
    if let Some(status) = existing {
        return Ok(Json(
            json!({"ok":true,"already_friends":status == "accepted"}),
        ));
    }

    let event = Event {
        action: Action::Request,
        request_id: Uuid::new_v4(),
        from: local_id,
        username,
        to: peer_id,
        destination: body.domain,
        message: body.message,
        encrypted: None,
        group: None,
    };
    sqlx::query(
        "INSERT INTO federated_contacts
                 (request_id, local_id, peer_domain, peer_id, peer_username, direction, message)
                 VALUES (?, ?, ?, ?, ?, 'outgoing', ?)",
    )
    .bind(event.request_id.to_string())
    .bind(&user.0.id)
    .bind(&event.destination)
    .bind(peer_id.to_string())
    .bind(body.username)
    .bind(&event.message)
    .execute(&mut *tx)
    .await
    .map_err(database_error)?;
    store_event(&mut tx, &user.0.id, &event).await?;
    tx.commit().await.map_err(database_error)?;
    Ok(Json(json!({"ok":true})))
}

async fn list(State(state): State<Arc<AppState>>, user: AuthUser) -> ApiResult {
    let rows: Vec<(String,String,String,String,String,Option<String>,Option<String>)> = sqlx::query_as(
        "SELECT CONVERT(c.peer_domain USING utf8mb4), CONVERT(c.request_id USING utf8mb4),
                c.peer_username,c.direction,c.status,c.message,c.remark
         FROM federated_contacts c JOIN federation_timeline_servers s ON s.domain = c.peer_domain AND s.enabled = 1
         WHERE c.local_id = ? AND (c.status = 'accepted' OR
              (c.status = 'pending' AND c.created_at >= UTC_TIMESTAMP() - INTERVAL 7 DAY))
         ORDER BY c.created_at DESC LIMIT 200",
    ).bind(&user.0.id).fetch_all(&state.db).await.map_err(database_error)?;
    let contacts = rows.into_iter().map(|(domain,id,username,direction,status,message,remark)| {
        json!({"domain":domain,"id":id,"username":username,"direction":direction,"status":status,"message":message,"remark":remark})
    }).collect::<Vec<_>>();
    Ok(Json(json!(contacts)))
}

async fn accept(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path((domain, id)): Path<(String, Uuid)>,
) -> ApiResult {
    if !enabled(&state.db, &domain).await? {
        return Err(StatusCode::FORBIDDEN);
    }
    let mut tx = state.db.begin().await.map_err(database_error)?;
    let username = lock_local_user(&mut tx, &user.0.id).await?;
    let peer: String = sqlx::query_scalar(
        "SELECT CONVERT(peer_id USING utf8mb4) FROM federated_contacts
         WHERE local_id = ? AND peer_domain = ? AND request_id = ? AND direction = 'incoming'
         AND status = 'pending' AND created_at >= UTC_TIMESTAMP() - INTERVAL 7 DAY",
    )
    .bind(&user.0.id)
    .bind(&domain)
    .bind(id.to_string())
    .fetch_optional(&mut *tx)
    .await
    .map_err(database_error)?
    .ok_or(StatusCode::NOT_FOUND)?;
    sqlx::query("UPDATE federated_contacts SET status = 'accepted' WHERE peer_domain = ? AND request_id = ?")
        .bind(&domain).bind(id.to_string()).execute(&mut *tx).await.map_err(database_error)?;
    let event = Event {
        action: Action::Accept,
        request_id: id,
        from: Uuid::parse_str(&user.0.id).map_err(|_| StatusCode::UNAUTHORIZED)?,
        username,
        to: Uuid::parse_str(&peer).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
        destination: domain,
        message: None,
        encrypted: None,
        group: None,
    };
    store_event(&mut tx, &user.0.id, &event).await?;
    tx.commit().await.map_err(database_error)?;
    Ok(Json(json!({"ok":true})))
}

async fn remove(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path((domain, id)): Path<(String, Uuid)>,
) -> ApiResult {
    let mut tx = state.db.begin().await.map_err(database_error)?;
    lock_local_user(&mut tx, &user.0.id).await?;
    let peer: Option<String> = sqlx::query_scalar(
        "SELECT CONVERT(peer_id USING utf8mb4) FROM federated_contacts
         WHERE local_id = ? AND peer_domain = ? AND request_id = ?",
    )
    .bind(&user.0.id)
    .bind(&domain)
    .bind(id.to_string())
    .fetch_optional(&mut *tx)
    .await
    .map_err(database_error)?;
    if let Some(peer) = peer {
        sqlx::query(
            "UPDATE federated_contacts SET status = 'deleted'
                     WHERE local_id = ? AND peer_domain = ? AND peer_id = ?",
        )
        .bind(&user.0.id)
        .bind(&domain)
        .bind(&peer)
        .execute(&mut *tx)
        .await
        .map_err(database_error)?;
        sqlx::query("DELETE o FROM federated_contact_outbox o JOIN federated_contacts c
                     ON c.peer_domain = o.peer_domain AND c.request_id = o.request_id AND c.local_id = o.local_id
                     WHERE c.local_id = ? AND c.peer_domain = ? AND c.peer_id = ?")
            .bind(&user.0.id).bind(&domain).bind(peer)
            .execute(&mut *tx).await.map_err(database_error)?;
    }
    tx.commit().await.map_err(database_error)?;
    Ok(Json(json!({"ok":true})))
}

#[derive(Serialize, Deserialize)]
struct Proof {
    proof: String,
    destination: String,
}

fn valid_proof(proof: &str) -> bool {
    proof.len() == 64 && proof.bytes().all(|byte| byte.is_ascii_hexdigit())
}

async fn prove(
    State(state): State<Arc<AppState>>,
    Json(body): Json<Proof>,
) -> Result<([(header::HeaderName, &'static str); 1], Json<Event>), StatusCode> {
    if !valid_proof(&body.proof) || !enabled(&state.db, &body.destination).await? {
        return Err(StatusCode::NOT_FOUND);
    }
    let payload: String = sqlx::query_scalar(
        "SELECT payload FROM federated_contact_outbox WHERE proof = ? AND peer_domain = ? AND expires_at > UTC_TIMESTAMP()",
    ).bind(body.proof).bind(body.destination).fetch_optional(&state.db).await.map_err(database_error)?
        .ok_or(StatusCode::NOT_FOUND)?;
    let event = serde_json::from_str(&payload).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(event)))
}

async fn receive(State(state): State<Arc<AppState>>, Json(notice): Json<Notice>) -> ApiResult {
    let home = state
        .federation
        .domain
        .as_deref()
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    if !valid_proof(&notice.proof)
        || notice.origin == home
        || !enabled(&state.db, &notice.origin).await?
    {
        return Err(StatusCode::FORBIDDEN);
    }
    static INBOUND_FETCHES: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(16);
    let _permit = INBOUND_FETCHES
        .try_acquire()
        .map_err(|_| StatusCode::TOO_MANY_REQUESTS)?;
    // The HTTPS origin supplies its own stored event. The notice cannot assert account
    // identity or consent by itself, and fetching never follows redirects.
    let client = peer_client(&notice.origin).await?;
    let Some(event): Option<Event> = peer_json(
        &notice.origin,
        client
            .post(format!(
                "https://{}/federation/v1/contacts/proof",
                notice.origin
            ))
            .json(&Proof {
                proof: notice.proof,
                destination: home.to_owned(),
            }),
        48_000,
    )
    .await?
    else {
        return Err(StatusCode::NOT_FOUND);
    };
    if event.destination != home
        || event.username.is_empty()
        || event.username.chars().count() > 64
        || event
            .message
            .as_ref()
            .is_some_and(|text| text.chars().count() > 512)
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    if event.from.is_nil() || event.to.is_nil() || event.request_id.is_nil() {
        return Err(StatusCode::BAD_REQUEST);
    }
    if matches!(event.action, Action::Profile) {
        return share_profile(&state, &notice.origin, &event).await;
    }
    apply_event(&state, &notice.origin, event).await?;
    Ok(Json(json!({"ok":true})))
}

async fn apply_event(state: &AppState, origin: &str, event: Event) -> Result<(), StatusCode> {
    let recipient = event.to.to_string();
    let peer = event.from.to_string();
    let request = event.request_id.to_string();
    let mut tx = state.db.begin().await.map_err(database_error)?;
    lock_local_user(&mut tx, &recipient).await?;
    let affected_group = event
        .group
        .as_ref()
        .filter(|group| state.federation.domain.as_deref() == Some(group.host.as_str()))
        .map(|group| group.group.to_string());
    let mut signal = None;
    let mut message_id = None;
    let notification = match event.action {
        Action::GroupInvite
        | Action::GroupAccept
        | Action::GroupCancel
        | Action::GroupQrJoin
        | Action::GroupQrReady => "federated_group_invite_changed",
        Action::Text => "federated_text_received",
        Action::Signal => "federated_signal",
        _ => "friendship_changed",
    };
    match event.action {
        Action::Request => {
            sqlx::query(
                "INSERT INTO federated_contacts (request_id, local_id, peer_domain, peer_id, peer_username, direction, status, message)
                 SELECT ?, ?, ?, ?, ?, 'incoming',
                  IF(EXISTS (SELECT 1 FROM federated_contacts
                    WHERE local_id = ? AND peer_domain = ? AND peer_id = ? AND status = 'accepted'), 'deleted', 'pending'),
                  ? ON DUPLICATE KEY UPDATE request_id = federated_contacts.request_id",
            ).bind(&request).bind(&recipient).bind(origin).bind(&peer).bind(event.username)
                .bind(&recipient).bind(origin).bind(&peer).bind(event.message)
                .execute(&mut *tx).await.map_err(database_error)?;
        }
        Action::Accept => {
            sqlx::query(
                "UPDATE federated_contacts SET status = 'accepted'
                         WHERE peer_domain = ? AND request_id = ? AND local_id = ? AND peer_id = ?
                         AND direction = 'outgoing' AND status = 'pending'
                         AND created_at >= UTC_TIMESTAMP() - INTERVAL 7 DAY",
            )
            .bind(origin)
            .bind(&request)
            .bind(&recipient)
            .bind(&peer)
            .execute(&mut *tx)
            .await
            .map_err(database_error)?;
        }
        Action::Profile => return Err(StatusCode::BAD_REQUEST),
        Action::Signal => {
            let data: Signal = serde_json::from_str(event.message.as_deref().unwrap_or(""))
                .map_err(|_| StatusCode::BAD_REQUEST)?;
            apply_signal(&mut tx, &recipient, origin, &request, &peer, &data, true).await?;
            signal = Some(data);
        }
        Action::Text => {
            let encrypted = event.encrypted.ok_or(StatusCode::BAD_REQUEST)?;
            let home = state
                .federation
                .domain
                .as_deref()
                .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
            let from = format!("{peer}@{origin}");
            let to = format!("{recipient}@{home}");
            if !valid_text(
                &encrypted.header,
                &encrypted.ciphertext,
                &from,
                &to,
                "recipient",
            ) {
                return Err(StatusCode::BAD_REQUEST);
            }
            let allowed: Option<i32> = sqlx::query_scalar(
                "SELECT 1 FROM federated_contacts WHERE local_id=? AND peer_domain=? AND peer_id=?
                 AND request_id=? AND status='accepted' LIMIT 1",
            )
            .bind(&recipient)
            .bind(origin)
            .bind(&peer)
            .bind(&request)
            .fetch_optional(&mut *tx)
            .await
            .map_err(database_error)?;
            if allowed.is_none() {
                return Err(StatusCode::FORBIDDEN);
            }
            let inserted = sqlx::query(
                "INSERT INTO federated_private_messages
                (id,local_id,peer_domain,peer_id,outgoing,ciphertext,header)
                VALUES (?, ?, ?, ?, FALSE, ?, ?) ON DUPLICATE KEY UPDATE seq=seq",
            )
            .bind(encrypted.id.to_string())
            .bind(&recipient)
            .bind(origin)
            .bind(&peer)
            .bind(encrypted.ciphertext)
            .bind(encrypted.header)
            .execute(&mut *tx)
            .await
            .map_err(database_error)?;
            if inserted.rows_affected() == 0 {
                tx.commit().await.map_err(database_error)?;
                return Ok(());
            }
            message_id = Some(encrypted.id);
        }
        Action::GroupInvite
        | Action::GroupAccept
        | Action::GroupCancel
        | Action::GroupQrJoin
        | Action::GroupQrReady => {
            super::federated_groups::apply_group_event(state, &mut tx, origin, event).await?;
        }
    }
    tx.commit().await.map_err(database_error)?;
    if let Some(group) = affected_group {
        if let Ok(Some(epoch)) =
            sqlx::query_scalar::<_, u32>("SELECT key_epoch FROM `groups` WHERE id=?")
                .bind(&group)
                .fetch_optional(&state.db)
                .await
        {
            super::groups::notify_rotation(state, &group, epoch, None).await;
        }
    }
    state.ws_clients.send_to_user(
        &recipient,
        json!({"type":notification, "domain":origin, "request_id":request, "signal":signal, "message_id":message_id}),
    );
    Ok(())
}

pub(super) async fn accepted_contact(
    db: &sqlx::MySqlPool,
    local: &str,
    domain: &str,
    id: Uuid,
) -> Result<(String, String), StatusCode> {
    if !enabled(db, domain).await? {
        return Err(StatusCode::FORBIDDEN);
    }
    sqlx::query_as(
        "SELECT CONVERT(peer_id USING utf8mb4), peer_username FROM federated_contacts
                    WHERE local_id=? AND peer_domain=? AND request_id=? AND status='accepted'",
    )
    .bind(local)
    .bind(domain)
    .bind(id.to_string())
    .fetch_optional(db)
    .await
    .map_err(database_error)?
    .ok_or(StatusCode::NOT_FOUND)
}

#[derive(Deserialize)]
struct Remark {
    remark: Option<String>,
}

async fn save_remark(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path((domain, id)): Path<(String, Uuid)>,
    Json(input): Json<Remark>,
) -> ApiResult {
    accepted_contact(&state.db, &user.0.id, &domain, id).await?;
    let value = input
        .remark
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if value.is_some_and(|s| s.chars().count() > 128) {
        return Err(StatusCode::BAD_REQUEST);
    }
    sqlx::query("UPDATE federated_contacts SET remark=? WHERE local_id=? AND peer_domain=? AND request_id=? AND status='accepted'")
        .bind(value).bind(&user.0.id).bind(domain).bind(id.to_string()).execute(&state.db).await.map_err(database_error)?;
    Ok(Json(json!({"ok":true})))
}

// Only answer an origin-verified request for this exact accepted relationship.
// Do not add presence or profile fields to public WebFinger responses.
async fn share_profile(state: &AppState, origin: &str, event: &Event) -> ApiResult {
    let (nickname, avatar, online): (String,Option<String>,i8) = sqlx::query_as(
        "SELECT u.nickname,u.avatar,u.is_online FROM users u JOIN federated_contacts c ON c.local_id=u.id
         WHERE c.peer_domain=? AND c.request_id=? AND c.local_id=? AND c.peer_id=? AND c.status='accepted'")
        .bind(origin).bind(event.request_id.to_string()).bind(event.to.to_string()).bind(event.from.to_string())
        .fetch_optional(&state.db).await.map_err(database_error)?.ok_or(StatusCode::FORBIDDEN)?;
    let avatar = avatar.as_deref().and_then(super::federation::export_upload);
    Ok(Json(
        json!({"id":event.to,"nickname":nickname,"avatar":avatar,"is_online":online == 1}),
    ))
}

#[derive(Deserialize)]
struct PeerProfile {
    id: Uuid,
    nickname: String,
    avatar: Option<String>,
    is_online: bool,
}

async fn profile(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path((domain, id)): Path<(String, Uuid)>,
) -> ApiResult {
    let origin = state
        .federation
        .domain
        .clone()
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    let (peer, _) = accepted_contact(&state.db, &user.0.id, &domain, id).await?;
    let mut tx = state.db.begin().await.map_err(database_error)?;
    let username = lock_local_user(&mut tx, &user.0.id).await?;
    let event = Event {
        action: Action::Profile,
        request_id: id,
        username,
        from: Uuid::parse_str(&user.0.id).map_err(|_| StatusCode::UNAUTHORIZED)?,
        to: Uuid::parse_str(&peer).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
        destination: domain.clone(),
        message: None,
        encrypted: None,
        group: None,
    };
    let proof = prepare_event(&mut tx, &user.0.id, &event).await?;
    tx.commit().await.map_err(database_error)?;
    let client = peer_client(&domain).await?;
    let response = peer_json::<PeerProfile>(
        &domain,
        client
            .post(format!("https://{domain}/federation/v1/contacts/notice"))
            .json(&Notice {
                origin,
                proof: proof.clone(),
            }),
        8192,
    )
    .await;
    sqlx::query("DELETE FROM federated_contact_outbox WHERE proof=?")
        .bind(proof)
        .execute(&state.db)
        .await
        .map_err(database_error)?;
    let remote = response?.ok_or(StatusCode::NOT_FOUND)?;
    if remote.id != event.to || remote.nickname.chars().count() > 128 {
        return Err(StatusCode::BAD_GATEWAY);
    }
    let avatar = remote
        .avatar
        .as_deref()
        .and_then(super::federation::export_upload)
        .map(|path| format!("https://{domain}{path}"));
    Ok(Json(
        json!({"nickname":remote.nickname,"avatar":avatar,"is_online":remote.is_online}),
    ))
}

async fn chat_identity(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path((domain, id)): Path<(String, Uuid)>,
) -> ApiResult {
    let (peer, username) = accepted_contact(&state.db, &user.0.id, &domain, id).await?;
    let home = state
        .federation
        .domain
        .as_deref()
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    let profile = discover_user(&state, &username, &domain)
        .await?
        .ok_or(StatusCode::NOT_FOUND)?;
    let address = format!("{peer}@{domain}");
    if profile["id"].as_str() != Some(address.as_str()) {
        return Err(StatusCode::CONFLICT);
    }
    let ik = profile["ik_pub"]
        .as_str()
        .filter(|key| !key.is_empty())
        .ok_or(StatusCode::CONFLICT)?;
    let sign = profile["kem_pub"]
        .as_str()
        .filter(|key| !key.is_empty())
        .ok_or(StatusCode::CONFLICT)?;
    let (timer,remark): (u32,Option<String>) = sqlx::query_as("SELECT auto_delete, remark FROM federated_contacts WHERE local_id=? AND peer_domain=? AND request_id=?")
        .bind(&user.0.id).bind(&domain).bind(id.to_string()).fetch_one(&state.db).await.map_err(database_error)?;
    Ok(Json(
        json!({"auto_delete":timer,"remark":remark,"local":format!("{}@{home}", user.0.id),
                   "peer":{"id":address,"username":username,"ik_pub":ik,"kem_pub":sign}}),
    ))
}

#[derive(Deserialize)]
struct Cursor {
    after: Option<u64>,
}

async fn history(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path((domain, id)): Path<(String, Uuid)>,
    Query(cursor): Query<Cursor>,
) -> ApiResult {
    let (peer, _) = accepted_contact(&state.db, &user.0.id, &domain, id).await?;
    let home = state
        .federation
        .domain
        .as_deref()
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    let select =
        "SELECT seq, CONVERT(id USING utf8mb4), outgoing, ciphertext, header, created_at, read_at
                  FROM federated_private_messages WHERE local_id=? AND peer_domain=? AND peer_id=?";
    type Row = (
        u64,
        String,
        bool,
        String,
        String,
        chrono::NaiveDateTime,
        Option<chrono::NaiveDateTime>,
    );
    let rows: Vec<Row> = match cursor.after {
        Some(seq) => {
            sqlx::query_as(&format!("{select} AND seq>? ORDER BY seq LIMIT 100"))
                .bind(&user.0.id)
                .bind(&domain)
                .bind(&peer)
                .bind(seq)
                .fetch_all(&state.db)
                .await
        }
        None => {
            sqlx::query_as(&format!("{select} ORDER BY seq DESC LIMIT 100"))
                .bind(&user.0.id)
                .bind(&domain)
                .bind(&peer)
                .fetch_all(&state.db)
                .await
        }
    }
    .map_err(database_error)?;
    let local = format!("{}@{home}", user.0.id);
    let remote = format!("{peer}@{domain}");
    let mut entries = rows.into_iter().map(|(seq,id,outgoing,ciphertext,header,created,read_at)| {
        let (from,to) = if outgoing { (&local,&remote) } else { (&remote,&local) };
        let mut item = json!({"seq":seq,"id":id,"from":from,"to":to,"msg_type":"text","ts":created.and_utc().timestamp_millis()});
        item["read_at"]=json!(read_at.map(|ts| ts.and_utc().timestamp_millis()));
        if outgoing {
            item["self_ciphertext"]=json!(ciphertext);
            item["self_header"]=json!(header);
        } else {
            item["ciphertext"]=json!(ciphertext);
            item["header"]=json!(header);
        }
        item
    }).collect::<Vec<_>>();
    if cursor.after.is_none() {
        entries.reverse();
    }
    Ok(Json(json!(entries)))
}

pub(super) fn valid_text(header: &str, ciphertext: &str, from: &str, to: &str, copy: &str) -> bool {
    if ciphertext.is_empty() || ciphertext.len() > 32_000 || header.len() > 4_096 {
        return false;
    }
    let Some(data) = header.strip_prefix("pps1.") else {
        return false;
    };
    let Ok(value) = serde_json::from_str::<Value>(data) else {
        return false;
    };
    let Some(fields) = value["fields"].as_array() else {
        return false;
    };
    fields.len() == 9
        && fields[0] == "PaperPhone-signed-private-v1"
        && fields[1] == from
        && fields[2] == to
        && fields[3] == "text"
        && fields[4] == copy
        && value["signature"]
            .as_str()
            .is_some_and(|sig| !sig.is_empty())
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Signal {
    Typing,
    Read {
        ids: Vec<Uuid>,
    },
    Timer {
        seconds: u32,
        #[serde(default)]
        version: i64,
    },
}

async fn apply_signal(
    tx: &mut Transaction<'_, MySql>,
    local: &str,
    domain: &str,
    request: &str,
    peer: &str,
    signal: &Signal,
    incoming: bool,
) -> Result<(), StatusCode> {
    let version: i64 = sqlx::query_scalar("SELECT timer_version FROM federated_contacts
        WHERE local_id=? AND peer_domain=? AND request_id=? AND peer_id=? AND status='accepted' FOR UPDATE")
        .bind(local).bind(domain).bind(request).bind(peer)
        .fetch_optional(&mut **tx).await.map_err(database_error)?.ok_or(StatusCode::FORBIDDEN)?;
    match signal {
        Signal::Typing => {}
        Signal::Timer {
            seconds,
            version: next,
        } => {
            if !matches!(*seconds, 0 | 86400 | 259200 | 604800 | 2592000)
                || *next > chrono::Utc::now().timestamp_millis() + 60_000
            {
                return Err(StatusCode::BAD_REQUEST);
            }
            if *next > version {
                sqlx::query(
                    "UPDATE federated_contacts SET auto_delete=?, timer_version=?
                    WHERE local_id=? AND peer_domain=? AND request_id=?",
                )
                .bind(seconds)
                .bind(next)
                .bind(local)
                .bind(domain)
                .bind(request)
                .execute(&mut **tx)
                .await
                .map_err(database_error)?;
            }
        }
        Signal::Read { ids } => {
            if ids.is_empty() || ids.len() > 10 {
                return Err(StatusCode::BAD_REQUEST);
            }
            for id in ids {
                sqlx::query("UPDATE federated_private_messages SET read_at=UTC_TIMESTAMP(3)
                    WHERE local_id=? AND peer_domain=? AND peer_id=? AND outgoing=? AND id=? AND read_at IS NULL")
                    .bind(local).bind(domain).bind(peer).bind(incoming).bind(id.to_string())
                    .execute(&mut **tx).await.map_err(database_error)?;
            }
        }
    }
    Ok(())
}

async fn send_signal(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path((domain, request)): Path<(String, Uuid)>,
    Json(mut signal): Json<Signal>,
) -> ApiResult {
    let (peer, _) = accepted_contact(&state.db, &user.0.id, &domain, request).await?;
    let mut tx = state.db.begin().await.map_err(database_error)?;
    let username = lock_local_user(&mut tx, &user.0.id).await?;
    if let Signal::Timer { version, .. } = &mut signal {
        *version = chrono::Utc::now().timestamp_millis();
    }
    apply_signal(
        &mut tx,
        &user.0.id,
        &domain,
        &request.to_string(),
        &peer,
        &signal,
        false,
    )
    .await?;
    let event = Event {
        action: Action::Signal,
        request_id: request,
        from: Uuid::parse_str(&user.0.id).map_err(|_| StatusCode::UNAUTHORIZED)?,
        username,
        to: Uuid::parse_str(&peer).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
        destination: domain,
        message: Some(serde_json::to_string(&signal).map_err(|_| StatusCode::BAD_REQUEST)?),
        encrypted: None,
        group: None,
    };
    store_event(&mut tx, &user.0.id, &event).await?;
    tx.commit().await.map_err(database_error)?;
    Ok(Json(json!({"ok":true})))
}

async fn send_text(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path((domain, request)): Path<(String, Uuid)>,
    Json(body): Json<OutgoingText>,
) -> ApiResult {
    if !enabled(&state.db, &domain).await? {
        return Err(StatusCode::FORBIDDEN);
    }
    let home = state
        .federation
        .domain
        .as_deref()
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    let local = Uuid::parse_str(&user.0.id).map_err(|_| StatusCode::UNAUTHORIZED)?;
    let mut tx = state.db.begin().await.map_err(database_error)?;
    let username = lock_local_user(&mut tx, &user.0.id).await?;
    let peer: String = sqlx::query_scalar(
        "SELECT CONVERT(peer_id USING utf8mb4) FROM federated_contacts
                    WHERE local_id=? AND peer_domain=? AND request_id=? AND status='accepted'",
    )
    .bind(&user.0.id)
    .bind(&domain)
    .bind(request.to_string())
    .fetch_optional(&mut *tx)
    .await
    .map_err(database_error)?
    .ok_or(StatusCode::NOT_FOUND)?;
    let from = format!("{local}@{home}");
    let to = format!("{peer}@{domain}");
    if body.recipient.id.is_nil()
        || !valid_text(
            &body.recipient.header,
            &body.recipient.ciphertext,
            &from,
            &to,
            "recipient",
        )
        || !valid_text(&body.self_header, &body.self_ciphertext, &from, &to, "self")
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    let msg = body.recipient.id.to_string();
    let exists: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM federated_private_messages WHERE local_id=? AND peer_domain=? AND peer_id=? AND outgoing=TRUE AND id=?")
        .bind(&user.0.id).bind(&domain).bind(&peer).bind(&msg).fetch_optional(&mut *tx).await.map_err(database_error)?;
    if exists.is_some() {
        return Ok(Json(json!({"ok":true})));
    }
    sqlx::query("INSERT INTO federated_private_messages (id,local_id,peer_domain,peer_id,outgoing,ciphertext,header)
                 VALUES (?,?,?,?,TRUE,?,?)")
        .bind(&msg).bind(&user.0.id).bind(&domain).bind(&peer)
        .bind(body.self_ciphertext).bind(body.self_header).execute(&mut *tx).await.map_err(database_error)?;
    let event = Event {
        action: Action::Text,
        request_id: request,
        from: local,
        username,
        to: Uuid::parse_str(&peer).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
        destination: domain,
        message: None,
        encrypted: Some(body.recipient),
        group: None,
    };
    store_event(&mut tx, &user.0.id, &event).await?;
    tx.commit().await.map_err(database_error)?;
    Ok(Json(json!({"ok":true})))
}

pub async fn deliver(state: Arc<AppState>) {
    let Some(origin) = state.federation.domain.clone() else {
        return;
    };
    let mut timer = tokio::time::interval(Duration::from_secs(5));
    let mut cleanup = tokio::time::interval(Duration::from_secs(60));
    loop {
        tokio::select! {
            _ = timer.tick() => {}
            _ = cleanup.tick() => {
                if let Err(error) = purge_expired(&state.db).await {
                    tracing::warn!(%error, "Unable to expire federated messages");
                }
                continue;
            }
        }
        if let Err(error) = deliver_batch(&state, &origin).await {
            tracing::warn!(%error, "Unable to process federation contact queue");
        }
    }
}

async fn purge_expired(db: &sqlx::MySqlPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "DELETE m FROM federated_contacts c JOIN federated_private_messages m
        ON m.local_id=c.local_id AND m.peer_domain=c.peer_domain AND m.peer_id=c.peer_id
        WHERE c.status='accepted' AND c.auto_delete > 0
        AND m.created_at < DATE_SUB(NOW(), INTERVAL c.auto_delete SECOND)",
    )
    .execute(db)
    .await?;
    Ok(())
}

async fn deliver_batch(state: &AppState, origin: &str) -> Result<(), sqlx::Error> {
    let rows: Vec<(String,String)> = sqlx::query_as(
        "SELECT CONVERT(o.proof USING utf8mb4), CONVERT(o.peer_domain USING utf8mb4)
         FROM federated_contact_outbox o JOIN federation_timeline_servers s ON s.domain = o.peer_domain AND s.enabled = 1
         WHERE o.delivered = FALSE AND o.next_attempt <= UTC_TIMESTAMP() AND o.expires_at > UTC_TIMESTAMP()
         ORDER BY o.next_attempt LIMIT 10",
    ).fetch_all(&state.db).await?;
    for (proof, domain) in rows {
        if !valid_domain(&domain) {
            continue;
        }
        let claimed = sqlx::query(
            "UPDATE federated_contact_outbox SET next_attempt = UTC_TIMESTAMP() + INTERVAL 1 MINUTE
             WHERE proof = ? AND delivered = FALSE AND next_attempt <= UTC_TIMESTAMP()",
        )
        .bind(&proof)
        .execute(&state.db)
        .await?;
        if claimed.rows_affected() == 0 {
            continue;
        }
        let Ok(client) = peer_client(&domain).await else {
            continue;
        };
        let request = client
            .post(format!("https://{domain}/federation/v1/contacts/notice"))
            .json(&Notice {
                origin: origin.to_owned(),
                proof: proof.clone(),
            });
        let result = super::federation::send_peer_request(&domain, request).await;
        if result.is_ok_and(|response| response.status().is_success()) {
            sqlx::query("UPDATE federated_contact_outbox SET delivered = TRUE WHERE proof = ?")
                .bind(proof)
                .execute(&state.db)
                .await?;
        }
    }
    sqlx::query(
        "DELETE FROM federated_contact_outbox WHERE expires_at <= UTC_TIMESTAMP() LIMIT 100",
    )
    .execute(&state.db)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::extract::Path;

    #[tokio::test]
    #[ignore = "requires PP_GROUP_TEST_MYSQL_SOCKET pointing to isolated MySQL"]
    async fn request_accept_and_delete_cannot_be_replayed() {
        let socket = std::env::var("PP_GROUP_TEST_MYSQL_SOCKET").unwrap();
        let options = sqlx::mysql::MySqlConnectOptions::new()
            .socket(&socket)
            .username("root")
            .charset("utf8mb4");
        let admin = sqlx::MySqlPool::connect_with(options.clone())
            .await
            .unwrap();
        let schema = format!("pp_contact_{}", Uuid::new_v4().simple());
        sqlx::query(&format!("CREATE DATABASE `{schema}`"))
            .execute(&admin)
            .await
            .unwrap();
        let db = sqlx::MySqlPool::connect_with(options.database(&schema))
            .await
            .unwrap();
        crate::db::mysql::run_schema(&db).await;

        let local = Uuid::new_v4();
        let remote = Uuid::new_v4();
        let request = Uuid::new_v4();
        let domain = "peer.example.org";
        sqlx::query("INSERT INTO users (id, username, nickname, password, ik_pub, spk_pub, spk_sig, kem_pub)
                     VALUES (?, 'alice', 'Alice', '', '', '', '', '')")
            .bind(local.to_string()).execute(&db).await.unwrap();
        sqlx::query("INSERT INTO federation_timeline_servers (domain, enabled) VALUES (?, TRUE)")
            .bind(domain)
            .execute(&db)
            .await
            .unwrap();
        let config = crate::config::Config::from_env();
        let token =
            crate::auth::jwt::sign_token(&local.to_string(), "alice", None, &config.jwt_secret);
        let user = || AuthUser(crate::auth::jwt::verify_token(&token, &config.jwt_secret).unwrap());
        let state = Arc::new(AppState {
            config: config.clone(),
            redis: crate::db::redis::create_redis_pool(&config),
            db: db.clone(),
            ws_clients: Default::default(),
            federation: super::super::federation::FederationConfig {
                domain: Some("home.example.org".into()),
                publish_timeline: false,
            },
        });
        let incoming = || Event {
            action: Action::Request,
            request_id: request,
            from: remote,
            username: "bob".into(),
            to: local,
            destination: "home.example.org".into(),
            message: Some("hello".into()),
            encrypted: None,
            group: None,
        };
        apply_event(&state, domain, incoming()).await.unwrap();
        apply_event(&state, domain, incoming()).await.unwrap();
        assert_eq!(
            list(State(state.clone()), user())
                .await
                .unwrap()
                .0
                .as_array()
                .unwrap()
                .len(),
            1
        );
        let profile_event = || Event {
            action: Action::Profile,
            ..incoming()
        };
        assert_eq!(
            share_profile(&state, domain, &profile_event())
                .await
                .unwrap_err(),
            StatusCode::FORBIDDEN
        );
        let _ = accept(
            State(state.clone()),
            user(),
            Path((domain.to_owned(), request)),
        )
        .await
        .unwrap();
        let proof: String =
            sqlx::query_scalar("SELECT CONVERT(proof USING utf8mb4) FROM federated_contact_outbox")
                .fetch_one(&db)
                .await
                .unwrap();
        let (_, Json(accepted)) = prove(
            State(state.clone()),
            Json(Proof {
                proof: proof.clone(),
                destination: domain.into(),
            }),
        )
        .await
        .unwrap();
        assert!(matches!(accepted.action, Action::Accept));
        assert_eq!(accepted.request_id, request);
        assert_eq!(accepted.from, local);
        assert_eq!(accepted.to, remote);
        let _ = save_remark(
            State(state.clone()),
            user(),
            Path((domain.to_owned(), request)),
            Json(Remark {
                remark: Some("  private alias ".into()),
            }),
        )
        .await
        .unwrap();
        assert_eq!(
            list(State(state.clone()), user()).await.unwrap().0[0]["remark"],
            "private alias"
        );
        let shared = share_profile(&state, domain, &profile_event())
            .await
            .unwrap()
            .0;
        assert!(shared["nickname"].is_string());
        assert!(shared["is_online"].is_boolean());
        assert!(shared.get("remark").is_none());
        assert_eq!(
            share_profile(&state, "wrong.example.org", &profile_event())
                .await
                .unwrap_err(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            share_profile(
                &state,
                domain,
                &Event {
                    from: Uuid::new_v4(),
                    ..profile_event()
                }
            )
            .await
            .unwrap_err(),
            StatusCode::FORBIDDEN
        );
        let mut tx = db.begin().await.unwrap();
        let token = prepare_event(
            &mut tx,
            &local.to_string(),
            &Event {
                action: Action::Profile,
                destination: domain.to_owned(),
                ..accepted
            },
        )
        .await
        .unwrap();
        let direct: bool =
            sqlx::query_scalar("SELECT delivered FROM federated_contact_outbox WHERE proof=?")
                .bind(token)
                .fetch_one(&mut *tx)
                .await
                .unwrap();
        assert!(direct);
        tx.rollback().await.unwrap();
        let _ = remove(
            State(state.clone()),
            user(),
            Path((domain.to_owned(), request)),
        )
        .await
        .unwrap();
        assert_eq!(
            share_profile(&state, domain, &profile_event())
                .await
                .unwrap_err(),
            StatusCode::FORBIDDEN
        );
        apply_event(&state, domain, incoming()).await.unwrap();
        assert_eq!(
            list(State(state.clone()), user()).await.unwrap().0,
            json!([])
        );
        assert!(prove(
            State(state.clone()),
            Json(Proof {
                proof,
                destination: domain.into()
            })
        )
        .await
        .is_err());

        let outgoing = Uuid::new_v4();
        sqlx::query("INSERT INTO federated_contacts (request_id, local_id, peer_domain, peer_id, peer_username, direction, status)
                     VALUES (?, ?, ?, ?, 'bob', 'outgoing', 'pending')")
            .bind(outgoing.to_string()).bind(local.to_string()).bind(domain).bind(remote.to_string()).execute(&db).await.unwrap();
        let receipt = || Event {
            request_id: outgoing,
            action: Action::Accept,
            ..incoming()
        };
        apply_event(&state, domain, receipt()).await.unwrap();
        assert_eq!(
            list(State(state.clone()), user()).await.unwrap().0[0]["status"],
            "accepted"
        );
        let local_address = format!("{local}@home.example.org");
        let peer_address = format!("{remote}@{domain}");
        let header = |from: &str, to: &str, copy: &str| {
            format!(
                "pps1.{}",
                json!({
                    "fields":["PaperPhone-signed-private-v1",from,to,"text",copy,"ik","peer ik","sign","hybrid header"],
                    "signature":"client-verified-signature",
                })
            )
        };
        let message_id = Uuid::new_v4();
        let _ = send_text(
            State(state.clone()),
            user(),
            Path((domain.to_owned(), outgoing)),
            Json(OutgoingText {
                recipient: EncryptedText {
                    id: message_id,
                    ciphertext: "recipient-ciphertext".into(),
                    header: header(&local_address, &peer_address, "recipient"),
                },
                self_ciphertext: "local-history-ciphertext".into(),
                self_header: header(&local_address, &peer_address, "self"),
            }),
        )
        .await
        .unwrap();
        let outbound: String = sqlx::query_scalar("SELECT payload FROM federated_contact_outbox")
            .fetch_one(&db)
            .await
            .unwrap();
        assert!(outbound.contains("recipient-ciphertext"));
        assert!(!outbound.contains("local-history-ciphertext"));
        let incoming_text = || Event {
            request_id: outgoing,
            action: Action::Text,
            message: None,
            encrypted: Some(EncryptedText {
                id: message_id,
                ciphertext: "incoming-ciphertext".into(),
                header: header(&peer_address, &local_address, "recipient"),
            }),
            ..incoming()
        };
        apply_event(&state, domain, incoming_text()).await.unwrap();
        apply_event(&state, domain, incoming_text()).await.unwrap();
        let saved = history(
            State(state.clone()),
            user(),
            Path((domain.to_owned(), outgoing)),
            Query(Cursor { after: None }),
        )
        .await
        .unwrap()
        .0;
        assert_eq!(saved.as_array().unwrap().len(), 2);
        assert_eq!(saved[0]["self_ciphertext"], "local-history-ciphertext");
        assert!(saved[0].get("ciphertext").is_none());
        assert_eq!(saved[1]["ciphertext"], "incoming-ciphertext");
        let signal = |data: Signal| Event {
            action: Action::Signal,
            request_id: outgoing,
            message: Some(serde_json::to_string(&data).unwrap()),
            ..incoming()
        };
        apply_event(
            &state,
            domain,
            signal(Signal::Read {
                ids: vec![message_id],
            }),
        )
        .await
        .unwrap();
        let read: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM federated_private_messages WHERE read_at IS NOT NULL AND outgoing=TRUE")
            .fetch_one(&db).await.unwrap();
        assert_eq!(read, 1);
        let _ = send_signal(
            State(state.clone()),
            user(),
            Path((domain.to_owned(), outgoing)),
            Json(Signal::Timer {
                seconds: 86400,
                version: 0,
            }),
        )
        .await
        .unwrap();
        apply_event(
            &state,
            domain,
            signal(Signal::Timer {
                seconds: 0,
                version: 1,
            }),
        )
        .await
        .unwrap();
        assert_eq!(
            apply_event(
                &state,
                domain,
                signal(Signal::Timer {
                    seconds: 1,
                    version: 2
                })
            )
            .await,
            Err(StatusCode::BAD_REQUEST)
        );
        sqlx::query("UPDATE federated_private_messages SET created_at=NOW()-INTERVAL 2 DAY WHERE outgoing=TRUE").execute(&db).await.unwrap();
        purge_expired(&db).await.unwrap();
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM federated_private_messages")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(count, 1);
        let _ = remove(
            State(state.clone()),
            user(),
            Path((domain.to_owned(), outgoing)),
        )
        .await
        .unwrap();
        apply_event(&state, domain, receipt()).await.unwrap();
        assert_eq!(
            list(State(state.clone()), user()).await.unwrap().0,
            json!([])
        );

        assert_eq!(
            apply_event(&state, domain, incoming_text())
                .await
                .unwrap_err(),
            StatusCode::FORBIDDEN
        );

        db.close().await;
        sqlx::query(&format!("DROP DATABASE `{schema}`"))
            .execute(&admin)
            .await
            .unwrap();
    }
}
