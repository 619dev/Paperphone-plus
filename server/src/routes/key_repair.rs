use crate::AppState;
use axum::{http::StatusCode, Json};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{MySql, Transaction};

type Error = (StatusCode, Json<Value>);
fn conflict() -> Error {
    (
        StatusCode::CONFLICT,
        Json(
            json!({"error":"Identity repair requires the updated client and matching device keys"}),
        ),
    )
}
pub(super) fn db_error(e: sqlx::Error) -> Error {
    tracing::error!(%e, "Identity repair transaction failed");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({"error":"Identity repair failed"})),
    )
}

#[derive(Deserialize)]
pub(super) struct Bundle {
    reset_id: String,
    pub(super) ik_pub: String,
    kem_pub: String,
    spk_pub: String,
    spk_sig: String,
    prekeys: Vec<super::auth::PrekeyItem>,
}

fn decode<const N: usize>(s: &str) -> Result<[u8; N], Error> {
    URL_SAFE_NO_PAD
        .decode(s)
        .ok()
        .and_then(|v| v.try_into().ok())
        .filter(|v| *v != [0; N])
        .ok_or_else(conflict)
}

impl Bundle {
    fn validate(&self) -> Result<(), Error> {
        decode::<32>(&self.ik_pub)?;
        let sign = decode::<32>(&self.kem_pub)?;
        let spk = decode::<32>(&self.spk_pub)?;
        let sig = decode::<64>(&self.spk_sig)?;
        ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, sign)
            .verify(&spk, &sig)
            .map_err(|_| conflict())?;
        if self.prekeys.len() != 20 {
            return Err(conflict());
        }
        let mut seen = std::collections::HashSet::new();
        for (i, k) in self.prekeys.iter().enumerate() {
            if k.key_id != i as i32 || !seen.insert(decode::<32>(&k.opk_pub)?) {
                return Err(conflict());
            }
        }
        Ok(())
    }
}

// The caller already owns the users row lock. Never issue a session before
// the current generation and device have been checked, including TOTP logins.
pub(super) async fn install(
    tx: &mut Transaction<'_, MySql>,
    id: &str,
    bundle: Option<&Bundle>,
) -> Result<Vec<(String, u32)>, Error> {
    let (reset, ik, sign): (Option<String>, String, String) =
        sqlx::query_as("SELECT key_reset_id,ik_pub,kem_pub FROM users WHERE id=? FOR UPDATE")
            .bind(id)
            .fetch_one(&mut **tx)
            .await
            .map_err(db_error)?;
    let Some(reset) = reset else {
        if bundle.is_some() {
            return Err(conflict());
        }
        return Ok(vec![]);
    };
    let b = bundle
        .filter(|b| b.reset_id == reset)
        .ok_or_else(conflict)?;
    if !ik.is_empty() {
        if ik != b.ik_pub || sign != b.kem_pub {
            return Err(conflict());
        }
        return Ok(vec![]);
    }
    b.validate()?;
    sqlx::query("UPDATE users SET ik_pub=?,spk_pub=?,spk_sig=?,kem_pub=? WHERE id=?")
        .bind(&b.ik_pub)
        .bind(&b.spk_pub)
        .bind(&b.spk_sig)
        .bind(&b.kem_pub)
        .bind(id)
        .execute(&mut **tx)
        .await
        .map_err(db_error)?;
    for k in &b.prekeys {
        sqlx::query("INSERT INTO prekeys(user_id,key_id,opk_pub) VALUES(?,?,?)")
            .bind(id)
            .bind(k.key_id)
            .bind(&k.opk_pub)
            .execute(&mut **tx)
            .await
            .map_err(db_error)?;
    }
    let groups: Vec<String> =
        sqlx::query_scalar("SELECT group_id FROM group_members WHERE user_id=? ORDER BY group_id")
            .bind(id)
            .fetch_all(&mut **tx)
            .await
            .map_err(db_error)?;
    let mut changes = vec![];
    for group in groups {
        let epoch = super::groups::lock_epoch(tx, &group).await?;
        let next = super::groups::advance_epoch(tx, &group, epoch).await?;
        changes.push((group, next));
    }
    Ok(changes)
}

pub(super) async fn reset(state: &AppState, id: &str, username: &str) -> Result<(), Error> {
    let mut tx = state.db.begin().await.map_err(db_error)?;
    let current: Option<(String, String, Option<String>)> =
        sqlx::query_as("SELECT username,ik_pub,key_reset_id FROM users WHERE id=? FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(db_error)?;
    let (name, ik, reset_id) = current
        .filter(|(name, _, _)| name == username)
        .ok_or_else(conflict)?;
    if ik.is_empty() && reset_id.is_some() {
        return Err(conflict());
    }
    sqlx::query("UPDATE users SET key_reset_id=?,ik_pub='',spk_pub='',spk_sig='',kem_pub='',password_reset_version=password_reset_version+1 WHERE id=?")
        .bind(uuid::Uuid::new_v4().to_string()).bind(id).execute(&mut *tx).await.map_err(db_error)?;
    sqlx::query("DELETE FROM prekeys WHERE user_id=?")
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
    sqlx::query("UPDATE sessions SET revoked=1 WHERE user_id=? AND revoked=0")
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
    tx.commit().await.map_err(db_error)?;
    state.ws_clients.revoke_all(id);
    tracing::info!(user_id=id,username=%name,"Admin requested identity repair");
    Ok(())
}

#[cfg(test)]
#[path = "key_repair_tests.rs"]
mod tests;
