use std::sync::Arc;
use axum::{Router, routing::{get, delete}, extract::{State, Path, Query}, Json};
use serde::Deserialize;

use crate::AppState;
use crate::auth::middleware::AuthUser;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/private/{user_id}", get(get_private_messages))
        .route("/group/{group_id}", get(get_group_messages))
        .route("/sync", get(sync_messages))
        .route("/expired", delete(delete_expired))
}

#[derive(Deserialize)]
pub(super) struct PaginationQuery {
    pub(super) limit: Option<i64>,
    pub(super) before: Option<String>,
    pub(super) before_seq: Option<u64>,
    pub(super) after_seq: Option<u64>,
}

#[derive(Deserialize)]
struct SyncQuery { after: Option<u64>, limit: Option<i64> }

async fn sync_messages(
    State(state): State<Arc<AppState>>, auth: AuthUser, Query(params): Query<SyncQuery>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let after = params.after.unwrap_or(0);
    let limit = params.limit.unwrap_or(500).clamp(1, 1000);
    type Row = (u64,String,String,String,String,String,Option<String>,Option<String>,Option<String>,String,chrono::NaiveDateTime,Option<chrono::NaiveDateTime>,Option<String>,Option<i64>,Option<String>,Option<String>);
    let mut transaction = state.db.begin().await.map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error":e.to_string()}))))?;
    sqlx::query("SELECT id FROM message_sync_barrier WHERE id=1 FOR UPDATE").fetch_one(&mut *transaction).await
        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error":e.to_string()}))))?;
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT m.server_seq,m.id,m.type,m.from_id,m.to_id,m.ciphertext,m.header,m.self_ciphertext,m.self_header,m.msg_type,m.created_at,m.read_at,m.nonce,m.sender_key_version,u.nickname,m.client_msg_id
         FROM messages m LEFT JOIN users u ON u.id=m.from_id
         WHERE m.server_seq > ? AND (
           (m.type='private' AND (m.from_id=? OR m.to_id=?)) OR
           (m.type='group' AND EXISTS(SELECT 1 FROM group_members gm WHERE gm.group_id=m.to_id AND gm.user_id=? AND COALESCE(m.sender_key_version,0)>=gm.joined_epoch)
             AND EXISTS(SELECT 1 FROM `groups` g WHERE g.id=m.to_id AND (g.auto_delete=0 OR m.created_at>=DATE_SUB(NOW(), INTERVAL g.auto_delete SECOND))))
         ) ORDER BY m.server_seq ASC LIMIT ?"
    ).bind(after).bind(&auth.0.id).bind(&auth.0.id).bind(&auth.0.id).bind(limit)
      .fetch_all(&mut *transaction).await.map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error":e.to_string()}))))?;
    transaction.commit().await.map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error":e.to_string()}))))?;
    let mut messages = Vec::with_capacity(rows.len());
    let mut next_cursor = after;
    for (seq,id,kind,from_id,to_id,ciphertext,header,self_ct,self_hdr,msg_type,created,read_at,nonce,skv,nickname,client_msg_id) in rows {
        next_cursor = next_cursor.max(seq);
        let mut value = serde_json::json!({
            "server_seq":seq,"id":id,"from":from_id,"ciphertext":ciphertext,
            "header":header,"self_ciphertext":self_ct,"self_header":self_hdr,"msg_type":msg_type,
            "ts":created.and_utc().timestamp_millis(),"read_at":read_at.map(|r|r.and_utc().timestamp_millis()),
            "offline":true,"client_msg_id":client_msg_id
        });
        if kind == "group" {
            value["group_id"]=serde_json::json!(to_id);
            value["from_nickname"]=serde_json::json!(nickname);
            value["nonce"]=serde_json::json!(nonce);
            value["sender_key_version"]=serde_json::json!(skv);
        } else { value["to"]=serde_json::json!(to_id); }
        messages.push(value);
    }
    let has_more = messages.len() == limit as usize;
    Ok(Json(serde_json::json!({"messages":messages,"next_cursor":next_cursor,"has_more":has_more})))
}

async fn get_private_messages(
    State(state): State<Arc<AppState>>,
    auth: AuthUser,
    Path(user_id): Path<String>,
    Query(params): Query<PaginationQuery>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let limit = params.limit.unwrap_or(50).min(50000);

    // First, delete any expired private messages for this conversation
    sqlx::query(
        "DELETE m FROM messages m
         JOIN friends f ON (f.user_id = m.from_id AND f.friend_id = m.to_id)
         WHERE m.type = 'private'
           AND ((m.from_id = ? AND m.to_id = ?) OR (m.from_id = ? AND m.to_id = ?))
           AND f.auto_delete > 0
           AND m.created_at < DATE_SUB(NOW(), INTERVAL f.auto_delete SECOND)"
    )
    .bind(&auth.0.id).bind(&user_id).bind(&user_id).bind(&auth.0.id)
    .execute(&state.db).await.ok();

    let rows: Vec<(String, String, String, String, Option<String>, Option<String>, Option<String>, String, chrono::NaiveDateTime, Option<chrono::NaiveDateTime>)> = if let Some(before) = &params.before {
        sqlx::query_as(
            "SELECT id, from_id, to_id, ciphertext, header, self_ciphertext, self_header, msg_type, created_at, read_at
             FROM (
               SELECT * FROM messages
               WHERE type = 'private'
                 AND ((from_id = ? AND to_id = ?) OR (from_id = ? AND to_id = ?))
                 AND created_at < ?
               ORDER BY created_at DESC
               LIMIT ?
             ) sub ORDER BY created_at ASC"
        )
        .bind(&auth.0.id).bind(&user_id).bind(&user_id).bind(&auth.0.id)
        .bind(before).bind(limit)
        .fetch_all(&state.db).await.unwrap_or_default()
    } else {
        sqlx::query_as(
            "SELECT id, from_id, to_id, ciphertext, header, self_ciphertext, self_header, msg_type, created_at, read_at
             FROM (
               SELECT * FROM messages
               WHERE type = 'private'
                 AND ((from_id = ? AND to_id = ?) OR (from_id = ? AND to_id = ?))
               ORDER BY created_at DESC
               LIMIT ?
             ) sub ORDER BY created_at ASC"
        )
        .bind(&auth.0.id).bind(&user_id).bind(&user_id).bind(&auth.0.id)
        .bind(limit)
        .fetch_all(&state.db).await.unwrap_or_default()
    };

    let messages: Vec<serde_json::Value> = rows.iter().map(|(id, from_id, to_id, ct, hdr, self_ct, self_hdr, msg_type, created, read_at)| {
        serde_json::json!({
            "id": id, "from": from_id, "to": to_id,
            "ciphertext": ct, "header": hdr,
            "self_ciphertext": self_ct, "self_header": self_hdr,
            "msg_type": msg_type,
            "ts": created.and_utc().timestamp_millis(),
            "read_at": read_at.map(|r| r.and_utc().timestamp_millis()),
        })
    }).collect();

    Ok(Json(serde_json::json!(messages)))
}

async fn get_group_messages(
    State(state): State<Arc<AppState>>,
    auth: AuthUser,
    Path(group_id): Path<String>,
    Query(params): Query<PaginationQuery>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    if let Some(remote) = super::federated_group_chat::remote_binding(&state, &auth.0.id, &group_id).await? {
        let mut query = vec![("limit",params.limit.unwrap_or(50).clamp(1,1000).to_string())];
        if let Some(before) = params.before_seq { query.push(("before_seq", before.to_string())); }
        if let Some(after) = params.after_seq { query.push(("after_seq", after.to_string())); }
        return super::federated_group_chat::forward(&state,remote,&group_id,"history",None,&query).await;
    }
    group_history(&state,&group_id,&auth.0.id,params).await
}

pub(super) async fn group_history(state:&AppState, group_id:&str, actor:&str, params:PaginationQuery)
    -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let member: Option<(u32,)> = sqlx::query_as("SELECT joined_epoch FROM group_roster WHERE group_id=? AND user_id=?")
        .bind(&group_id).bind(actor).fetch_optional(&state.db).await
        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error":e.to_string()}))))?;
    let joined = member.ok_or_else(|| (axum::http::StatusCode::FORBIDDEN, Json(serde_json::json!({"error":"Not a group member"}))))?.0;
    let before_seq = params.before_seq.unwrap_or(u64::MAX);
    let limit = params.limit.unwrap_or(50).clamp(1,50000);

    // First, delete any expired group messages for this group
    sqlx::query(
        "DELETE m FROM messages m
         JOIN `groups` g ON g.id = m.to_id
         WHERE m.type = 'group' AND m.to_id = ?
           AND g.auto_delete > 0
           AND m.created_at < DATE_SUB(NOW(), INTERVAL g.auto_delete SECOND)"
    )
    .bind(&group_id)
    .execute(&state.db).await.ok();

    let rows: Vec<(String, String, String, Option<String>, String, chrono::NaiveDateTime, String, Option<String>, Option<String>, Option<i64>, u64)> = if let Some(after) = params.after_seq {
        sqlx::query_as(
            "SELECT m.id,m.from_id,m.ciphertext,m.header,m.msg_type,m.created_at,COALESCE(r.nickname,u.nickname,m.from_id),
                    u.avatar,m.nonce,m.sender_key_version,m.server_seq
             FROM messages m LEFT JOIN users u ON u.id=m.from_id
             LEFT JOIN group_roster r ON r.group_id=m.to_id AND r.user_id=m.from_id
             WHERE m.type='group' AND m.to_id=? AND m.server_seq>? AND COALESCE(m.sender_key_version,0)>=?
                AND EXISTS (SELECT 1 FROM group_roster p WHERE p.group_id=m.to_id AND p.user_id=?)
             ORDER BY m.server_seq LIMIT ?"
        ).bind(group_id).bind(after).bind(joined).bind(actor).bind(limit).fetch_all(&state.db).await
            .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR,Json(serde_json::json!({"error":e.to_string()}))))?
    } else if let Some(before) = &params.before {
        sqlx::query_as(
            "SELECT m.id, m.from_id, m.ciphertext, m.header, m.msg_type, m.created_at, COALESCE(r.nickname,u.nickname,m.from_id), u.avatar, m.nonce, m.sender_key_version, m.server_seq
             FROM (
               SELECT * FROM messages
               WHERE type = 'group' AND to_id = ? AND COALESCE(sender_key_version,0)>=? AND server_seq < ?
                 AND EXISTS (SELECT 1 FROM group_roster p WHERE p.group_id=messages.to_id AND p.user_id=?) AND created_at < ?
               ORDER BY server_seq DESC LIMIT ?
             ) m LEFT JOIN users u ON u.id = m.from_id
             LEFT JOIN group_roster r ON r.group_id=m.to_id AND r.user_id=m.from_id
             ORDER BY m.server_seq ASC"
        )
        .bind(&group_id).bind(joined).bind(before_seq).bind(actor).bind(before).bind(limit)
        .fetch_all(&state.db).await.map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error":e.to_string()}))))?
    } else {
        sqlx::query_as(
            "SELECT m.id, m.from_id, m.ciphertext, m.header, m.msg_type, m.created_at, COALESCE(r.nickname,u.nickname,m.from_id), u.avatar, m.nonce, m.sender_key_version, m.server_seq
             FROM (
               SELECT * FROM messages
               WHERE type = 'group' AND to_id = ? AND COALESCE(sender_key_version,0)>=? AND server_seq < ?
                 AND EXISTS (SELECT 1 FROM group_roster p WHERE p.group_id=messages.to_id AND p.user_id=?)
               ORDER BY server_seq DESC LIMIT ?
             ) m LEFT JOIN users u ON u.id = m.from_id
             LEFT JOIN group_roster r ON r.group_id=m.to_id AND r.user_id=m.from_id
             ORDER BY m.server_seq ASC"
        )
        .bind(&group_id).bind(joined).bind(before_seq).bind(actor).bind(limit)
        .fetch_all(&state.db).await.map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error":e.to_string()}))))?
    };

    let messages: Vec<serde_json::Value> = rows.iter().map(|(id, from_id, ct, hdr, msg_type, created, nickname, avatar, nonce, sender_key_version, server_seq)| {
        let mut msg = serde_json::json!({
            "id": id, "from": from_id, "group_id":group_id, "server_seq":server_seq,
            "from_nickname": nickname, "from_avatar": avatar,
            "ciphertext": ct, "header": hdr,
            "msg_type": msg_type,
            "ts": created.and_utc().timestamp_millis(),
        });
        if let Some(n) = nonce {
            msg["nonce"] = serde_json::json!(n);
        }
        if let Some(skv) = sender_key_version {
            msg["sender_key_version"] = serde_json::json!(skv);
        }
        msg
    }).collect();

    Ok(Json(serde_json::json!(messages)))
}

async fn delete_expired(
    State(state): State<Arc<AppState>>,
    _auth: AuthUser,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    // Delete expired private messages based on auto_delete settings
    sqlx::query(
        "DELETE m FROM messages m
         JOIN friends f ON (f.user_id = m.from_id AND f.friend_id = m.to_id)
         WHERE m.type = 'private' AND f.auto_delete > 0
           AND m.created_at < DATE_SUB(NOW(), INTERVAL f.auto_delete SECOND)"
    )
    .execute(&state.db).await.ok();

    // Delete expired group messages
    sqlx::query(
        "DELETE m FROM messages m
         JOIN `groups` g ON g.id = m.to_id
         WHERE m.type = 'group' AND g.auto_delete > 0
           AND m.created_at < DATE_SUB(NOW(), INTERVAL g.auto_delete SECOND)"
    )
    .execute(&state.db).await.ok();

    Ok(Json(serde_json::json!({ "ok": true })))
}
