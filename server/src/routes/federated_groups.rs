use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post},
    Json, Router,
};
use rand::{rngs::OsRng, RngCore};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{MySql, Transaction};
use uuid::Uuid;

use crate::{auth::middleware::AuthUser, AppState};

use super::{
    federated_contacts::{accepted_contact, enabled, lock_local_user, store_event, Action, Event},
    federation::database_error,
};

const INVITE_LIFETIME_SECONDS: u64 = 7 * 24 * 60 * 60;

type ApiResult = Result<Json<Value>, StatusCode>;

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct GroupInvite {
    id: Uuid,
    pub(super) group: Uuid,
    name: String,
    pub(super) host: String,
    expires_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    access_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    identity: Option<(String, String)>,
}

#[derive(Deserialize)]
struct NewInvite {
    domain: String,
    contact: Uuid,
}

pub(super) fn api() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(incoming))
        .route("/qr", post(join_qr))
        .route("/groups/{group}", get(outgoing).post(invite))
        .route("/{host}/{id}/accept", post(accept))
        .route("/{host}/{id}", delete(cancel))
}

fn now() -> u64 {
    chrono::Utc::now().timestamp().max(0) as u64
}

fn outcome() -> Json<Value> {
    Json(json!({"ok":true}))
}

fn local_uuid(id: &str) -> Result<Uuid, StatusCode> {
    Uuid::parse_str(id).map_err(|_| StatusCode::UNAUTHORIZED)
}

fn local_domain(state: &AppState) -> Result<&str, StatusCode> {
    state
        .federation
        .domain
        .as_deref()
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)
}

fn new_access_key() -> String {
    let mut bytes = [0; 32];
    OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub(super) fn valid_access_key(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

#[derive(Deserialize)]
struct QrJoin {
    host: String,
    owner: Uuid,
    group: Uuid,
    code: Uuid,
}

async fn join_qr(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Json(body): Json<QrJoin>,
) -> ApiResult {
    let home = local_domain(&state)?;
    if body.host == home {
        return super::groups::join_by_invite(State(state), user, Path(body.code.to_string()))
            .await
            .map_err(|(status, _)| status);
    }
    if !enabled(&state.db, &body.host).await? {
        return Err(StatusCode::FORBIDDEN);
    }
    let local = local_uuid(&user.0.id)?;
    let mut tx = state.db.begin().await.map_err(database_error)?;
    let username = lock_local_user(&mut tx, &user.0.id).await?;
    let (ik, sign): (String, String) =
        sqlx::query_as("SELECT ik_pub,kem_pub FROM users WHERE id=?")
            .bind(&user.0.id)
            .fetch_one(&mut *tx)
            .await
            .map_err(database_error)?;
    if !valid_identity(&ik, &sign) {
        return Err(StatusCode::CONFLICT);
    }
    let event = Event {
        action: Action::GroupQrJoin,
        request_id: Uuid::new_v4(),
        from: local,
        username,
        to: body.owner,
        destination: body.host.clone(),
        message: None,
        encrypted: None,
        group: Some(GroupInvite {
            id: body.code,
            group: body.group,
            name: "QR".into(),
            host: body.host,
            expires_at: now() + INVITE_LIFETIME_SECONDS,
            access_key: None,
            identity: Some((ik, sign)),
        }),
    };
    store_event(&mut tx, &user.0.id, &event).await?;
    tx.commit().await.map_err(database_error)?;
    Ok(Json(json!({"queued":true})))
}

fn valid_identity(ik: &str, sign: &str) -> bool {
    !ik.is_empty() && !sign.is_empty() && ik.len() <= 128 && sign.len() <= 128
}

async fn invite(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(group): Path<Uuid>,
    Json(body): Json<NewInvite>,
) -> ApiResult {
    let host = local_domain(&state)?;
    let owner = local_uuid(&user.0.id)?;
    let (peer, peer_username) =
        accepted_contact(&state.db, &user.0.id, &body.domain, body.contact).await?;
    let mut tx = state.db.begin().await.map_err(database_error)?;
    let username = lock_local_user(&mut tx, &user.0.id).await?;
    let name: String =
        sqlx::query_scalar("SELECT name FROM `groups` WHERE id=? AND owner_id=? FOR UPDATE")
            .bind(group.to_string())
            .bind(&user.0.id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(database_error)?
            .ok_or(StatusCode::FORBIDDEN)?;
    if !has_contact(
        &mut tx,
        &user.0.id,
        &body.domain,
        &peer,
        &body.contact.to_string(),
    )
    .await?
    {
        return Err(StatusCode::FORBIDDEN);
    }

    let active: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM federated_group_invites WHERE host_domain=? AND group_id=? AND peer_domain=? AND peer_id=?
         AND local_id=? AND direction='outgoing' AND access_key IS NOT NULL AND (status='accepted' OR (status='pending' AND expires_at>?)) LIMIT 1",
    ).bind(host).bind(group.to_string()).bind(&body.domain).bind(&peer).bind(&user.0.id)
        .bind(now()).fetch_optional(&mut *tx).await.map_err(database_error)?;
    if active.is_some() {
        return Ok(outcome());
    }

    let invitation = GroupInvite {
        id: Uuid::new_v4(),
        group,
        name,
        host: host.to_owned(),
        expires_at: now() + INVITE_LIFETIME_SECONDS,
        access_key: Some(new_access_key()),
        identity: None,
    };
    let event = Event {
        action: Action::GroupInvite,
        request_id: body.contact,
        from: owner,
        username,
        to: Uuid::parse_str(&peer).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
        destination: body.domain,
        message: None,
        encrypted: None,
        group: None,
    };
    insert(
        &mut tx,
        &invitation,
        &user.0.id,
        &event.destination,
        &peer,
        &peer_username,
        event.request_id,
        "outgoing",
        "pending",
    )
    .await?;
    store_event(
        &mut tx,
        &user.0.id,
        &Event {
            group: Some(invitation),
            ..event
        },
    )
    .await?;
    tx.commit().await.map_err(database_error)?;
    Ok(outcome())
}

async fn incoming(State(state): State<Arc<AppState>>, user: AuthUser) -> ApiResult {
    list(&state.db, &user.0.id, None).await
}

async fn outgoing(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(group): Path<Uuid>,
) -> ApiResult {
    let group = group.to_string();
    let owned: Option<i32> = sqlx::query_scalar("SELECT 1 FROM `groups` WHERE id=? AND owner_id=?")
        .bind(&group)
        .bind(&user.0.id)
        .fetch_optional(&state.db)
        .await
        .map_err(database_error)?;
    if owned.is_none() {
        return Err(StatusCode::FORBIDDEN);
    }
    list(&state.db, &user.0.id, Some(&group)).await
}

async fn list(db: &sqlx::MySqlPool, user: &str, group: Option<&str>) -> ApiResult {
    type Row = (String, String, String, String, String, String, String);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT CONVERT(host_domain USING utf8mb4), CONVERT(invite_id USING utf8mb4), group_name,
                CONVERT(peer_domain USING utf8mb4), peer_username, status, CONVERT(group_id USING utf8mb4)
         FROM federated_group_invites
         WHERE local_id=? AND access_key IS NOT NULL AND (status='accepted' OR (status='pending' AND expires_at>?))
           AND ((? IS NULL AND direction='incoming'
                AND EXISTS (SELECT 1 FROM federation_timeline_servers s
                            WHERE s.enabled=1 AND s.domain=federated_group_invites.peer_domain))
               OR (direction='outgoing' AND group_id=?))
         ORDER BY expires_at DESC LIMIT 100",
    )
    .bind(user)
    .bind(now())
    .bind(group)
    .bind(group)
    .fetch_all(db)
    .await
    .map_err(database_error)?;
    Ok(Json(
        json!(rows.into_iter().map(|(host,id,name,domain,username,status,group_id)| json!({
        "host":host,"id":id,"group_id":group_id,"group_name":name,"domain":domain,"username":username,"status":status
    })).collect::<Vec<_>>()),
    ))
}

async fn accept(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path((host, id)): Path<(String, Uuid)>,
) -> ApiResult {
    respond(&state, &user.0.id, &host, id, true).await
}

async fn cancel(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path((host, id)): Path<(String, Uuid)>,
) -> ApiResult {
    respond(&state, &user.0.id, &host, id, false).await
}

async fn respond(state: &AppState, user: &str, host: &str, id: Uuid, accept: bool) -> ApiResult {
    let local = local_domain(state)?;
    let mut tx = state.db.begin().await.map_err(database_error)?;
    let username = lock_local_user(&mut tx, user).await?;
    type Row = (String, String, String, String, String, String, String, u64);
    let (group, name, peer_domain, peer, contact, direction, status, expires_at): Row = sqlx::query_as(
        "SELECT CONVERT(group_id USING utf8mb4), group_name, CONVERT(peer_domain USING utf8mb4),
                CONVERT(peer_id USING utf8mb4), CONVERT(contact_id USING utf8mb4), direction, status, expires_at
         FROM federated_group_invites WHERE host_domain=? AND invite_id=? AND local_id=?",
    ).bind(host).bind(id.to_string()).bind(user).fetch_optional(&mut *tx).await.map_err(database_error)?
        .ok_or(StatusCode::NOT_FOUND)?;
    if status == "cancelled" || (accept && status == "accepted") {
        return Ok(outcome());
    }
    if accept
        && (direction != "incoming"
            || expires_at <= now()
            || !has_contact(&mut tx, user, &peer_domain, &peer, &contact).await?
            || sqlx::query_scalar::<_, bool>(
                "SELECT enabled FROM federation_timeline_servers WHERE domain=?",
            )
            .bind(&peer_domain)
            .fetch_optional(&mut *tx)
            .await
            .map_err(database_error)?
                != Some(true))
    {
        return Err(StatusCode::FORBIDDEN);
    }
    if direction == "outgoing" && host == local {
        sqlx::query("SELECT id FROM `groups` WHERE id=? FOR UPDATE")
            .bind(&group)
            .fetch_optional(&mut *tx)
            .await
            .map_err(database_error)?;
    }
    let identity = if accept {
        let keys: (String, String) = sqlx::query_as("SELECT ik_pub, kem_pub FROM users WHERE id=?")
            .bind(user)
            .fetch_one(&mut *tx)
            .await
            .map_err(database_error)?;
        if keys.0.is_empty() || keys.1.is_empty() || keys.0.len() > 128 || keys.1.len() > 128 {
            return Err(StatusCode::CONFLICT);
        }
        Some(keys)
    } else {
        None
    };
    if direction == "outgoing" && host != local {
        return Err(StatusCode::FORBIDDEN);
    }
    if accept && status == "accepted" {
        return Ok(outcome());
    }
    if !accept && direction == "outgoing" && status == "accepted" {
        revoke_epoch(&mut tx, &group, id).await?;
    }
    sqlx::query("UPDATE federated_group_invites SET status=? WHERE host_domain=? AND invite_id=? AND local_id=?")
        .bind(if accept { "accepted" } else { "cancelled" }).bind(host).bind(id.to_string()).bind(user)
        .execute(&mut *tx).await.map_err(database_error)?;
    let event = Event {
        action: if accept {
            Action::GroupAccept
        } else {
            Action::GroupCancel
        },
        request_id: Uuid::parse_str(&contact).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
        from: local_uuid(user)?,
        username,
        to: Uuid::parse_str(&peer).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
        destination: peer_domain,
        message: None,
        encrypted: None,
        group: Some(GroupInvite {
            id,
            group: Uuid::parse_str(&group).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
            name,
            host: host.to_owned(),
            expires_at,
            access_key: None,
            identity,
        }),
    };
    store_event(&mut tx, user, &event).await?;
    tx.commit().await.map_err(database_error)?;
    Ok(outcome())
}

async fn revoke_epoch(
    tx: &mut Transaction<'_, MySql>,
    group: &str,
    actor: Uuid,
) -> Result<u32, StatusCode> {
    let epoch = super::groups::lock_epoch(tx, group)
        .await
        .map_err(|(s, _)| s)?;
    sqlx::query("DELETE FROM group_sender_key_distributions WHERE group_id=? AND to_id=?")
        .bind(group)
        .bind(actor.to_string())
        .execute(&mut **tx)
        .await
        .map_err(database_error)?;
    super::groups::advance_epoch(tx, group, epoch)
        .await
        .map_err(|(s, _)| s)
}

pub(super) async fn revoke_actor(
    state: &AppState,
    owner: &str,
    group: &str,
    actor: &str,
) -> Result<Option<u32>, StatusCode> {
    let Some(host) = state.federation.domain.as_deref() else {
        return Ok(None);
    };
    let exists:Option<String>=sqlx::query_scalar("SELECT local_id FROM federated_group_invites
         WHERE host_domain=? AND group_id=? AND invite_id=? AND direction='outgoing' AND status='accepted'")
        .bind(host).bind(group).bind(actor).fetch_optional(&state.db).await.map_err(database_error)?;
    let Some(found) = exists else {
        return Ok(None);
    };
    if found != owner {
        return Err(StatusCode::FORBIDDEN);
    }
    let _ = respond(
        state,
        owner,
        host,
        Uuid::parse_str(actor).map_err(|_| StatusCode::BAD_REQUEST)?,
        false,
    )
    .await?;
    let epoch: u32 = sqlx::query_scalar("SELECT key_epoch FROM `groups` WHERE id=?")
        .bind(group)
        .fetch_one(&state.db)
        .await
        .map_err(database_error)?;
    super::groups::notify_rotation(state, group, epoch, Some(actor)).await;
    Ok(Some(epoch))
}

pub(super) async fn leave_remote_group(
    state: &AppState,
    user: &str,
    group: &str,
) -> Result<Option<Json<Value>>, StatusCode> {
    let row:Option<(String,String)>=sqlx::query_as(
        "SELECT CONVERT(host_domain USING utf8mb4),CONVERT(invite_id USING utf8mb4) FROM federated_group_invites
         WHERE local_id=? AND group_id=? AND direction='incoming' AND status='accepted' LIMIT 1"
    ).bind(user).bind(group).fetch_optional(&state.db).await.map_err(database_error)?;
    let Some((host, invite)) = row else {
        return Ok(None);
    };
    respond(
        state,
        user,
        &host,
        Uuid::parse_str(&invite).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
        false,
    )
    .await
    .map(Some)
}

pub(super) async fn cancel_on_disband(
    state: &AppState,
    tx: &mut Transaction<'_, MySql>,
    owner: &str,
    group: &str,
) -> Result<(), StatusCode> {
    let Some(host) = state.federation.domain.as_deref() else {
        return Ok(());
    };
    type Row = (String, String, String, String, String, u64);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT CONVERT(i.invite_id USING utf8mb4), i.group_name, CONVERT(i.peer_domain USING utf8mb4),
                CONVERT(i.peer_id USING utf8mb4), CONVERT(i.contact_id USING utf8mb4), i.expires_at
         FROM federated_group_invites i WHERE i.host_domain=? AND i.group_id=? AND i.local_id=?
           AND i.direction='outgoing' AND i.status IN ('pending','accepted') AND i.expires_at>?",
    ).bind(host).bind(group).bind(owner).bind(now()).fetch_all(&mut **tx).await.map_err(database_error)?;
    if rows.is_empty() {
        return Ok(());
    }
    let username: String = sqlx::query_scalar("SELECT username FROM users WHERE id=?")
        .bind(owner)
        .fetch_one(&mut **tx)
        .await
        .map_err(database_error)?;
    let parse = |value: &str| Uuid::parse_str(value).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR);
    let from = parse(owner)?;
    let group_id = parse(group)?;
    for (id, name, destination, peer, contact, expires_at) in rows {
        let event = Event {
            action: Action::GroupCancel,
            request_id: parse(&contact)?,
            from,
            username: username.clone(),
            to: parse(&peer)?,
            destination,
            message: None,
            encrypted: None,
            group: Some(GroupInvite {
                id: parse(&id)?,
                group: group_id,
                name,
                host: host.to_owned(),
                expires_at,
                access_key: None,
                identity: None,
            }),
        };
        store_event(tx, owner, &event).await?;
    }
    sqlx::query(
        "UPDATE federated_group_invites SET status='cancelled'
                 WHERE host_domain=? AND group_id=? AND local_id=? AND direction='outgoing'",
    )
    .bind(host)
    .bind(group)
    .bind(owner)
    .execute(&mut **tx)
    .await
    .map_err(database_error)?;
    Ok(())
}

async fn has_contact(
    tx: &mut Transaction<'_, MySql>,
    local: &str,
    domain: &str,
    peer: &str,
    contact: &str,
) -> Result<bool, StatusCode> {
    let row: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM federated_contacts WHERE local_id=? AND peer_domain=? AND peer_id=? AND request_id=? AND status='accepted'",
    ).bind(local).bind(domain).bind(peer).bind(contact).fetch_optional(&mut **tx).await.map_err(database_error)?;
    Ok(row.is_some())
}

async fn insert(
    tx: &mut Transaction<'_, MySql>,
    invite: &GroupInvite,
    local: &str,
    peer_domain: &str,
    peer: &str,
    username: &str,
    contact: Uuid,
    direction: &str,
    status: &str,
) -> Result<(), StatusCode> {
    sqlx::query("INSERT INTO federated_group_invites
        (host_domain,invite_id,group_id,group_name,local_id,peer_domain,peer_id,peer_username,contact_id,direction,status,expires_at,access_key)
        VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?) ON DUPLICATE KEY UPDATE invite_id=federated_group_invites.invite_id")
        .bind(&invite.host).bind(invite.id.to_string()).bind(invite.group.to_string()).bind(&invite.name)
        .bind(local).bind(peer_domain).bind(peer).bind(username).bind(contact.to_string()).bind(direction)
        .bind(status).bind(invite.expires_at).bind(&invite.access_key).execute(&mut **tx).await.map_err(database_error)?;
    Ok(())
}

pub(super) async fn apply_group_event(
    state: &AppState,
    tx: &mut Transaction<'_, MySql>,
    origin: &str,
    event: Event,
) -> Result<(), StatusCode> {
    let host = local_domain(state)?;
    let invite = event.group.ok_or(StatusCode::BAD_REQUEST)?;
    if invite.id.is_nil()
        || invite.group.is_nil()
        || invite.name.is_empty()
        || invite.name.chars().count() > 128
        || (invite.host != origin && invite.host != host)
        || invite.expires_at > now() + INVITE_LIFETIME_SECONDS + 300
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    let recipient = event.to.to_string();
    let peer = event.from.to_string();
    let contact = event.request_id.to_string();
    let incoming = invite.host == origin;

    match event.action {
        Action::GroupInvite if incoming && invite.expires_at > now() => {
            if !invite.access_key.as_deref().is_some_and(valid_access_key) {
                return Err(StatusCode::BAD_REQUEST);
            }
            if !has_contact(tx, &recipient, origin, &peer, &contact).await? {
                return Err(StatusCode::FORBIDDEN);
            }
            insert(
                tx,
                &invite,
                &recipient,
                origin,
                &peer,
                &event.username,
                event.request_id,
                "incoming",
                "pending",
            )
            .await?;
        }
        Action::GroupAccept if !incoming && invite.expires_at > now() => {
            if !has_contact(tx, &recipient, origin, &peer, &contact).await? {
                return Err(StatusCode::FORBIDDEN);
            }
            let (ik, sign) = invite.identity.ok_or(StatusCode::BAD_REQUEST)?;
            if ik.is_empty() || sign.is_empty() || ik.len() > 128 || sign.len() > 128 {
                return Err(StatusCode::BAD_REQUEST);
            }
            let locked: Option<String> =
                sqlx::query_scalar("SELECT id FROM `groups` WHERE id=? AND owner_id=? FOR UPDATE")
                    .bind(invite.group.to_string())
                    .bind(&recipient)
                    .fetch_optional(&mut **tx)
                    .await
                    .map_err(database_error)?;
            if locked.is_none() {
                return Err(StatusCode::NOT_FOUND);
            }
            let group_id = invite.group.to_string();
            let current: u32 = super::groups::lock_epoch(tx, &group_id)
                .await
                .map_err(|(s, _)| s)?;
            let pending: Option<i32> = sqlx::query_scalar(
                "SELECT 1 FROM federated_group_invites
                 WHERE host_domain=? AND invite_id=? AND group_id=? AND local_id=?
                 AND peer_domain=? AND peer_id=? AND contact_id=? AND direction='outgoing'
                 AND access_key IS NOT NULL AND status='pending' AND expires_at>?",
            )
            .bind(host)
            .bind(invite.id.to_string())
            .bind(&group_id)
            .bind(&recipient)
            .bind(origin)
            .bind(&peer)
            .bind(&contact)
            .bind(now())
            .fetch_optional(&mut **tx)
            .await
            .map_err(database_error)?;
            if pending.is_none() {
                return Ok(());
            }
            let count: i64 =
                sqlx::query_scalar("SELECT COUNT(*) FROM group_roster WHERE group_id=?")
                    .bind(&group_id)
                    .fetch_one(&mut **tx)
                    .await
                    .map_err(database_error)?;
            if count >= super::groups::MAX_GROUP_MEMBERS as i64 {
                return Err(StatusCode::CONFLICT);
            }
            let next = super::groups::advance_epoch(tx, &group_id, current)
                .await
                .map_err(|(s, _)| s)?;
            sqlx::query("UPDATE federated_group_invites SET status='accepted',peer_ik=?,peer_sign=?,joined_epoch=?
                         WHERE host_domain=? AND invite_id=?")
                .bind(ik).bind(sign).bind(next).bind(host).bind(invite.id.to_string())
                .execute(&mut **tx).await.map_err(database_error)?;
        }
        Action::GroupQrJoin if !incoming => {
            let (ik, sign) = invite.identity.as_ref().ok_or(StatusCode::BAD_REQUEST)?;
            if !valid_identity(ik, sign) {
                return Err(StatusCode::BAD_REQUEST);
            }
            let group_id = invite.group.to_string();
            let epoch = super::groups::lock_epoch(tx, &group_id)
                .await
                .map_err(|(s, _)| s)?;
            let (name, owner_name): (String, String) = sqlx::query_as(
                "SELECT g.name,u.username FROM group_invites q JOIN `groups` g ON g.id=q.group_id
                 JOIN users u ON u.id=g.owner_id WHERE q.id=? AND g.id=? AND q.created_by=g.owner_id
                   AND g.owner_id=? AND q.expires_at>NOW()",
            )
            .bind(invite.id.to_string())
            .bind(&group_id)
            .bind(&recipient)
            .fetch_optional(&mut **tx)
            .await
            .map_err(database_error)?
            .ok_or(StatusCode::FORBIDDEN)?;
            let receipt=sqlx::query("INSERT IGNORE INTO federated_group_qr_receipts (peer_domain,peer_id,request_id,group_id) VALUES (?,?,?,?)")
                .bind(origin).bind(&peer).bind(&contact).bind(&group_id).execute(&mut **tx).await.map_err(database_error)?;
            if receipt.rows_affected() == 0 {
                return Ok(());
            }
            let existing:Option<(String,String)>=sqlx::query_as("SELECT CONVERT(invite_id USING utf8mb4),CONVERT(access_key USING utf8mb4)
                FROM federated_group_invites WHERE host_domain=? AND group_id=? AND peer_domain=?
                AND peer_id=? AND direction='outgoing' AND status='accepted' AND joined_epoch IS NOT NULL LIMIT 1")
                .bind(host).bind(&group_id).bind(origin).bind(&peer)
                .fetch_optional(&mut **tx).await.map_err(database_error)?;
            let ready = if let Some((id, key)) = existing {
                GroupInvite {
                    id: Uuid::parse_str(&id).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
                    group: invite.group,
                    name,
                    host: host.into(),
                    expires_at: invite.expires_at,
                    access_key: Some(key),
                    identity: None,
                }
            } else {
                let count: i64 =
                    sqlx::query_scalar("SELECT COUNT(*) FROM group_roster WHERE group_id=?")
                        .bind(&group_id)
                        .fetch_one(&mut **tx)
                        .await
                        .map_err(database_error)?;
                if count >= super::groups::MAX_GROUP_MEMBERS as i64 {
                    return Err(StatusCode::CONFLICT);
                }
                let ready = GroupInvite {
                    id: Uuid::new_v4(),
                    group: invite.group,
                    name,
                    host: host.into(),
                    expires_at: invite.expires_at,
                    access_key: Some(new_access_key()),
                    identity: None,
                };
                insert(
                    tx,
                    &ready,
                    &recipient,
                    origin,
                    &peer,
                    &event.username,
                    event.request_id,
                    "outgoing",
                    "accepted",
                )
                .await?;
                let next = super::groups::advance_epoch(tx, &group_id, epoch)
                    .await
                    .map_err(|(s, _)| s)?;
                sqlx::query("UPDATE federated_group_invites SET peer_ik=?,peer_sign=?,joined_epoch=? WHERE host_domain=? AND invite_id=?")
                    .bind(ik).bind(sign).bind(next).bind(host).bind(ready.id.to_string())
                    .execute(&mut **tx).await.map_err(database_error)?;
                ready
            };
            store_event(
                tx,
                &recipient,
                &Event {
                    action: Action::GroupQrReady,
                    request_id: event.request_id,
                    from: event.to,
                    username: owner_name,
                    to: event.from,
                    destination: origin.into(),
                    message: None,
                    encrypted: None,
                    group: Some(ready),
                },
            )
            .await?;
        }
        Action::GroupQrReady if incoming => {
            if !invite.access_key.as_deref().is_some_and(valid_access_key) {
                return Err(StatusCode::BAD_REQUEST);
            }
            let proof: Option<i32> = sqlx::query_scalar(
                "SELECT 1 FROM federated_contact_outbox
                WHERE request_id=? AND local_id=? AND peer_domain=? AND expires_at>UTC_TIMESTAMP()
                AND JSON_UNQUOTE(JSON_EXTRACT(payload,'$.action'))='group_qr_join'
                AND JSON_UNQUOTE(JSON_EXTRACT(payload,'$.group.group'))=?
                AND JSON_UNQUOTE(JSON_EXTRACT(payload,'$.to'))=? LIMIT 1",
            )
            .bind(&contact)
            .bind(&recipient)
            .bind(origin)
            .bind(invite.group.to_string())
            .bind(&peer)
            .fetch_optional(&mut **tx)
            .await
            .map_err(database_error)?;
            if proof.is_none() {
                return Err(StatusCode::FORBIDDEN);
            }
            insert(
                tx,
                &invite,
                &recipient,
                origin,
                &peer,
                &event.username,
                event.request_id,
                "incoming",
                "accepted",
            )
            .await?;
        }
        Action::GroupCancel => {
            if !incoming {
                sqlx::query("SELECT id FROM `groups` WHERE id=? FOR UPDATE")
                    .bind(invite.group.to_string())
                    .fetch_optional(&mut **tx)
                    .await
                    .map_err(database_error)?;
            }
            if incoming
                && invite.expires_at > now()
                && has_contact(tx, &recipient, origin, &peer, &contact).await?
            {
                // A cancellation can overtake the invitation in the retry queue.
                insert(
                    tx,
                    &invite,
                    &recipient,
                    origin,
                    &peer,
                    &event.username,
                    event.request_id,
                    "incoming",
                    "cancelled",
                )
                .await?;
            }
            if !incoming {
                let active: Option<i32> = sqlx::query_scalar("SELECT 1 FROM federated_group_invites
                    WHERE host_domain=? AND group_id=? AND invite_id=? AND local_id=? AND peer_domain=?
                    AND peer_id=? AND direction='outgoing' AND status='accepted'")
                    .bind(host).bind(invite.group.to_string()).bind(invite.id.to_string()).bind(&recipient)
                    .bind(origin).bind(&peer).bind(&contact).fetch_optional(&mut **tx).await.map_err(database_error)?;
                if active.is_some() {
                    revoke_epoch(tx, &invite.group.to_string(), invite.id).await?;
                }
            }
            sqlx::query("UPDATE federated_group_invites SET status='cancelled'
                WHERE host_domain=? AND invite_id=? AND group_id=? AND local_id=? AND peer_domain=? AND peer_id=?
                AND direction=?")
                .bind(&invite.host).bind(invite.id.to_string()).bind(invite.group.to_string()).bind(&recipient)
                .bind(origin).bind(&peer).bind(if incoming { "incoming" } else { "outgoing" })
                .execute(&mut **tx).await.map_err(database_error)?;
        }
        _ => return Err(StatusCode::BAD_REQUEST),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore = "requires PP_GROUP_TEST_MYSQL_SOCKET pointing to isolated MySQL"]
    async fn group_admission_limits_history_and_rejects_stale_membership() {
        let socket = std::env::var("PP_GROUP_TEST_MYSQL_SOCKET").unwrap();
        let options = sqlx::mysql::MySqlConnectOptions::new()
            .socket(&socket)
            .username("root")
            .charset("utf8mb4");
        let admin = sqlx::MySqlPool::connect_with(options.clone())
            .await
            .unwrap();
        let schema = format!("pp_invite_{}", Uuid::new_v4().simple());
        sqlx::query(&format!("CREATE DATABASE `{schema}`"))
            .execute(&admin)
            .await
            .unwrap();
        let db = sqlx::MySqlPool::connect_with(options.database(&schema))
            .await
            .unwrap();
        crate::db::mysql::run_schema(&db).await;

        let owner = Uuid::new_v4();
        let peer = Uuid::new_v4();
        let local_group = Uuid::new_v4();
        let peer_group = Uuid::new_v4();
        let contact = Uuid::new_v4();
        let home = "home.example.org";
        let origin = "peer.example.org";
        sqlx::query(
            "INSERT INTO users (id,username,nickname,password,ik_pub,spk_pub,spk_sig,kem_pub)
                      VALUES (?,?,?,'','local-ik','','','local-sign')",
        )
        .bind(owner.to_string())
        .bind("alice")
        .bind("Alice")
        .execute(&db)
        .await
        .unwrap();
        sqlx::query("INSERT INTO `groups` (id,name,owner_id) VALUES (?,'Local test',?)")
            .bind(local_group.to_string())
            .bind(owner.to_string())
            .execute(&db)
            .await
            .unwrap();
        sqlx::query("INSERT INTO group_members (group_id,user_id,role) VALUES (?,?,'owner')")
            .bind(local_group.to_string())
            .bind(owner.to_string())
            .execute(&db)
            .await
            .unwrap();
        sqlx::query("INSERT INTO federation_timeline_servers (domain,enabled) VALUES (?,TRUE)")
            .bind(origin)
            .execute(&db)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO federated_contacts
                     (request_id,local_id,peer_domain,peer_id,peer_username,direction,status)
                     VALUES (?,?,?,?,?,'outgoing','accepted')",
        )
        .bind(contact.to_string())
        .bind(owner.to_string())
        .bind(origin)
        .bind(peer.to_string())
        .bind("bob")
        .execute(&db)
        .await
        .unwrap();

        let config = crate::config::Config::from_env();
        let token =
            crate::auth::jwt::sign_token(&owner.to_string(), "alice", None, &config.jwt_secret);
        let auth = || AuthUser(crate::auth::jwt::verify_token(&token, &config.jwt_secret).unwrap());
        let state = Arc::new(AppState {
            config: config.clone(),
            db: db.clone(),
            redis: crate::db::redis::create_redis_pool(&config),
            ws_clients: Default::default(),
            federation: super::super::federation::FederationConfig {
                domain: Some(home.into()),
                publish_timeline: false,
            },
        });
        let _ = invite(
            State(state.clone()),
            auth(),
            Path(local_group),
            Json(NewInvite {
                domain: origin.into(),
                contact,
            }),
        )
        .await
        .unwrap();
        let payload: String = sqlx::query_scalar("SELECT payload FROM federated_contact_outbox")
            .fetch_one(&db)
            .await
            .unwrap();
        let original: Event = serde_json::from_str(&payload).unwrap();
        let offered = original.group.unwrap();
        assert!(matches!(original.action, Action::GroupInvite));
        assert_eq!(original.to, peer);
        assert_eq!(offered.group, local_group);

        let make_event = |action, id, group, host: &str| Event {
            action,
            request_id: contact,
            from: peer,
            username: "bob".into(),
            to: owner,
            destination: home.into(),
            message: None,
            encrypted: None,
            group: Some(GroupInvite {
                id,
                group,
                host: host.into(),
                name: "test".into(),
                expires_at: offered.expires_at,
                access_key: Some(new_access_key()),
                identity: Some(("remote-ik".into(), "remote-sign".into())),
            }),
        };
        let apply = |event| {
            let state = state.clone();
            async move {
                let mut tx = state.db.begin().await.unwrap();
                apply_group_event(&state, &mut tx, origin, event)
                    .await
                    .unwrap();
                tx.commit().await.unwrap();
            }
        };
        let confirm = || make_event(Action::GroupAccept, offered.id, local_group, home);
        apply(confirm()).await;
        let group_text = local_group.to_string();
        let owner_text = owner.to_string();
        let actor = offered.id.to_string();
        let detail = super::super::groups::group_detail(&state, &group_text, &actor)
            .await
            .unwrap()
            .0;
        assert_eq!(detail["members"].as_array().unwrap().len(), 2);
        assert_eq!(detail["key_epoch"], 2);
        assert_eq!(detail["self_id"], actor);
        assert!(
            crate::routes::calls::local_group_call_recipients(&db, &group_text, &actor)
                .await
                .unwrap()
                .is_empty()
        );
        let _ = revoke_actor(&state, &owner_text, &group_text, &actor)
            .await
            .unwrap();
        apply(confirm()).await;
        assert!(
            super::super::groups::group_detail(&state, &group_text, &actor)
                .await
                .is_err()
        );
        let detail = super::super::groups::group_detail(&state, &group_text, &owner_text)
            .await
            .unwrap()
            .0;
        assert_eq!(detail["members"].as_array().unwrap().len(), 1);
        assert_eq!(detail["key_epoch"], 3);

        // QR admission uses the same roster and atomically advances its native Sender Key epoch.
        let qr = Uuid::new_v4();
        sqlx::query("INSERT INTO group_invites (id,group_id,created_by,expires_at) VALUES (?,?,?,NOW()+INTERVAL 1 DAY)")
            .bind(qr.to_string()).bind(&group_text).bind(&owner_text).execute(&db).await.unwrap();
        let qr_nonce = Uuid::new_v4();
        let qr_event = || {
            let mut event = make_event(Action::GroupQrJoin, qr, local_group, home);
            event.request_id = qr_nonce;
            event
        };
        apply(qr_event()).await;
        let qr_actor: String = sqlx::query_scalar(
            "SELECT CONVERT(invite_id USING utf8mb4) FROM federated_group_invites
              WHERE group_id=? AND status='accepted' AND direction='outgoing'",
        )
        .bind(&group_text)
        .fetch_one(&db)
        .await
        .unwrap();
        assert_ne!(actor, qr_actor);
        let detail = super::super::groups::group_detail(&state, &group_text, &qr_actor)
            .await
            .unwrap()
            .0;
        assert_eq!(detail["key_epoch"], 4);

        let users: Vec<_> = (0..1998)
            .map(|index| (Uuid::new_v4().to_string(), format!("test-{index}")))
            .collect();
        let mut seed_users = sqlx::QueryBuilder::<MySql>::new(
            "INSERT INTO users (id,username,nickname,password,ik_pub,spk_pub,spk_sig,kem_pub) ",
        );
        seed_users.push_values(&users, |mut row, (id, name)| {
            row.push_bind(id)
                .push_bind(name)
                .push_bind(name)
                .push_bind("")
                .push_bind("test-ik")
                .push_bind("")
                .push_bind("")
                .push_bind("test-sign");
        });
        seed_users.build().execute(&db).await.unwrap();
        let mut seed_members = sqlx::QueryBuilder::<MySql>::new(
            "INSERT INTO group_members (group_id,user_id,joined_epoch,muted) ",
        );
        seed_members.push_values(&users, |mut row, (id, _)| {
            row.push_bind(&group_text)
                .push_bind(id)
                .push_bind(4u32)
                .push_bind(true);
        });
        seed_members.build().execute(&db).await.unwrap();
        let detail = super::super::groups::group_detail(&state, &group_text, &qr_actor)
            .await
            .unwrap()
            .0;
        let members = detail["members"].as_array().unwrap();
        assert_eq!(members.len(), 2000);
        let distribution = serde_json::from_value(json!({
            "key_version":4,"distributions":members.iter().map(|member|json!({
                "to_id":member["id"],"encrypted_key":"test-envelope","header":"pps1.signed"
            })).collect::<Vec<_>>()
        }))
        .unwrap();
        let _ =
            super::super::groups::publish_sender_keys(&state, &group_text, &qr_actor, distribution)
                .await
                .unwrap();
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM group_sender_key_distributions WHERE group_id=?",
        )
        .bind(&group_text)
        .fetch_one(&db)
        .await
        .unwrap();
        assert_eq!(count, 2000);
        let mut sockets = Vec::new();
        for (index, id) in std::iter::once(&owner_text)
            .chain(users.iter().map(|(id, _)| id))
            .enumerate()
        {
            let (send, receive) = tokio::sync::mpsc::unbounded_channel();
            state.ws_clients.register(id, index, send, None);
            sockets.push(receive);
        }
        assert_eq!(sockets.len(), 1999);
        let client_message = Uuid::new_v4().to_string();
        let encrypted=serde_json::from_value(json!({
            "client_msg_id":client_message,"msg_type":"image","ciphertext":"encrypted descriptor","nonce":"nonce","sender_key_version":4,
            "header":format!("ppg1.{}",json!({"meta":{"group":group_text,"from":qr_actor,"epoch":4,"id":client_message,"type":"image","nonce":"nonce"},
                "signature":"verified-on-client"}))
        })).unwrap();
        let _ = super::super::federated_group_chat::store_group_message(
            &state,
            &group_text,
            &qr_actor,
            encrypted,
        )
        .await
        .unwrap();
        let stored: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM messages WHERE type='group' AND to_id=? AND client_msg_id=?",
        )
        .bind(&group_text)
        .bind(&client_message)
        .fetch_one(&db)
        .await
        .unwrap();
        assert_eq!(stored, 1);
        for socket in &mut sockets {
            let event: Value = serde_json::from_str(&socket.try_recv().unwrap()).unwrap();
            assert_eq!(event["group_id"], group_text);
            assert_eq!(event["client_msg_id"], client_message);
        }
        use axum::{
            body::{to_bytes, Body},
            http::Request,
            Router,
        };
        use tower::ServiceExt;
        let hosted = Router::new()
            .nest(
                "/federation/v1/groups",
                super::super::federated_group_chat::inbound(),
            )
            .with_state(state.clone());
        let qr_key:String=sqlx::query_scalar("SELECT CONVERT(access_key USING utf8mb4) FROM federated_group_invites WHERE invite_id=? AND direction='outgoing'")
            .bind(&qr_actor).fetch_one(&db).await.unwrap();
        let fetch_history = || {
            Request::builder()
                .uri(format!(
                    "/federation/v1/groups/{group_text}/history?after_seq=0"
                ))
                .header("authorization", format!("Bearer {qr_key}"))
                .body(Body::empty())
                .unwrap()
        };
        let response = hosted.clone().oneshot(fetch_history()).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let messages: Value =
            serde_json::from_slice(&to_bytes(response.into_body(), 1_000_000).await.unwrap())
                .unwrap();
        assert_eq!(messages.as_array().unwrap().len(), 1);
        assert_eq!(messages[0]["ciphertext"], "encrypted descriptor");

        let mut overflow = make_event(Action::GroupQrJoin, qr, local_group, home);
        overflow.request_id = Uuid::new_v4();
        overflow.from = Uuid::new_v4();
        let mut tx = db.begin().await.unwrap();
        assert_eq!(
            apply_group_event(&state, &mut tx, origin, overflow)
                .await
                .unwrap_err(),
            StatusCode::CONFLICT
        );
        tx.rollback().await.unwrap();
        let _ = revoke_actor(&state, &owner_text, &group_text, &qr_actor)
            .await
            .unwrap();
        assert_eq!(
            hosted.oneshot(fetch_history()).await.unwrap().status(),
            StatusCode::FORBIDDEN
        );
        apply(qr_event()).await;
        assert!(
            super::super::groups::group_detail(&state, &group_text, &qr_actor)
                .await
                .is_err()
        );

        let inbound_id = Uuid::new_v4();
        let incoming_event = || make_event(Action::GroupInvite, inbound_id, peer_group, origin);
        apply(make_event(
            Action::GroupCancel,
            inbound_id,
            peer_group,
            origin,
        ))
        .await;
        apply(incoming_event()).await;
        assert_eq!(
            list(&db, &owner.to_string(), None).await.unwrap().0,
            json!([])
        );

        let next_id = Uuid::new_v4();
        apply(make_event(Action::GroupInvite, next_id, peer_group, origin)).await;
        let _ = accept(State(state.clone()), auth(), Path((origin.into(), next_id)))
            .await
            .unwrap();
        assert_eq!(
            list(&db, &owner.to_string(), None).await.unwrap().0[0]["status"],
            "accepted"
        );

        db.close().await;
        sqlx::query(&format!("DROP DATABASE `{schema}`"))
            .execute(&admin)
            .await
            .unwrap();
    }
}
