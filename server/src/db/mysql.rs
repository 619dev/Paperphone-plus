use crate::config::Config;
use sqlx::mysql::{MySqlConnectOptions, MySqlPoolOptions};

pub async fn create_pool(config: &Config) -> sqlx::MySqlPool {
    // Be explicit about the client character set. In particular, search terms
    // arrive as bound parameters, so a connection negotiated as latin1 can
    // reject (or corrupt) Chinese text before MySQL evaluates the query.
    let options = MySqlConnectOptions::new()
        .host(&config.db_host)
        .port(config.db_port)
        .username(&config.db_user)
        .password(&config.db_pass)
        .database(&config.db_name)
        .charset("utf8mb4");

    let pool = MySqlPoolOptions::new()
        .max_connections(20)
        .min_connections(2)
        .connect_with(options)
        .await
        .expect("Failed to connect to MySQL");

    pool
}

pub async fn run_schema(pool: &sqlx::MySqlPool) {
    let schema = include_str!("schema.sql");
    // Split by semicolons and execute each statement
    for statement in schema.split(';') {
        // Strip leading comment lines (--) so they don't cause CREATE TABLE to be skipped
        let stmt: String = statement
            .lines()
            .filter(|line| !line.trim().starts_with("--"))
            .collect::<Vec<_>>()
            .join("\n");
        let stmt = stmt.trim();
        if stmt.is_empty() {
            continue;
        }
        if let Err(e) = sqlx::query(stmt).execute(pool).await {
            // ALTER TABLE migrations may fail with "Duplicate column name" etc.
            // — that's expected on repeated runs, so just log as debug.
            let msg = e.to_string();
            if msg.contains("Duplicate column") || msg.contains("Duplicate key name") {
                tracing::debug!("Migration already applied: {}", msg);
            } else {
                tracing::warn!("Schema statement skipped: {}", msg);
            }
        }
    }

    // CREATE TABLE IF NOT EXISTS does not update installations created with an
    // older/default character set. Repair only the two searchable columns and
    // only when needed, so this remains cheap on every normal startup.
    let incompatible_columns: Result<(i64,), _> = sqlx::query_as(
        "SELECT COUNT(*) \
         FROM information_schema.COLUMNS \
         WHERE TABLE_SCHEMA = DATABASE() \
           AND TABLE_NAME = 'users' \
           AND COLUMN_NAME IN ('username', 'nickname') \
           AND CHARACTER_SET_NAME <> 'utf8mb4'",
    )
    .fetch_one(pool)
    .await;

    match incompatible_columns {
        Ok((count,)) if count > 0 => {
            if let Err(e) = sqlx::query(
                "ALTER TABLE users \
                 MODIFY username VARCHAR(64) CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci NOT NULL, \
                 MODIFY nickname VARCHAR(128) CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci NOT NULL"
            )
            .execute(pool)
            .await
            {
                tracing::warn!("Unable to migrate searchable user fields to utf8mb4: {}", e);
            } else {
                tracing::info!("Migrated searchable user fields to utf8mb4");
            }
        }
        Ok(_) => {}
        Err(e) => tracing::warn!("Unable to inspect user field character sets: {}", e),
    }

    // These columns are protocol-critical: starting without them would accept
    // connections but silently fail every reliable send/sync operation.
    let reliability_columns: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM information_schema.COLUMNS
         WHERE TABLE_SCHEMA=DATABASE() AND (
           (TABLE_NAME='messages' AND COLUMN_NAME IN ('server_seq','client_msg_id')) OR
           (TABLE_NAME='sessions' AND COLUMN_NAME IN ('refresh_token_hash','refresh_expires_at'))
         )"
    ).fetch_one(pool).await.expect("Unable to verify reliability schema");
    assert_eq!(reliability_columns.0, 4, "Reliability schema migration incomplete; inspect the preceding database warnings");
    let group_columns: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM information_schema.COLUMNS WHERE TABLE_SCHEMA=DATABASE() AND ((TABLE_NAME='groups' AND COLUMN_NAME IN ('key_epoch','signed_protocol')) OR (TABLE_NAME='group_members' AND COLUMN_NAME='joined_epoch'))")
        .fetch_one(pool).await.expect("Unable to verify group security schema");
    assert_eq!(group_columns.0, 3, "Group security schema migration incomplete");
    let (pending,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM `groups` WHERE signed_protocol<>1 OR encrypted<>1").fetch_one(pool).await.expect("Unable to verify group protocol migration");
    assert_eq!(pending, 0, "Group protocol migration incomplete");
    sqlx::query("SELECT id FROM message_sync_barrier WHERE id=1").fetch_one(pool).await.expect("Message sync barrier migration incomplete");

    sqlx::query("SELECT inactivity_months, last_login_at FROM users LIMIT 0")
        .execute(pool).await.expect("Account inactivity schema migration incomplete");
    let pending: Option<(String,)> = sqlx::query_as("SELECT id FROM users WHERE last_login_at IS NULL LIMIT 1")
        .fetch_optional(pool).await.expect("Unable to verify account inactivity migration");
    assert!(pending.is_none(), "Existing account login timestamps were not backfilled");

    sqlx::query("SELECT federate FROM timeline_posts LIMIT 0")
        .execute(pool).await.expect("Timeline federation schema migration incomplete");
    sqlx::query("SELECT domain, enabled FROM federation_timeline_servers LIMIT 0")
        .execute(pool).await.expect("Federation server directory migration incomplete");

    sqlx::query("SELECT request_id, peer_id, status, remark, auto_delete, timer_version FROM federated_contacts LIMIT 0")
        .execute(pool).await.expect("Federated contact schema migration incomplete");
    sqlx::query("SELECT proof, request_id, next_attempt FROM federated_contact_outbox LIMIT 0")
        .execute(pool).await.expect("Federated contact outbox migration incomplete");

    sqlx::query("SELECT seq, local_id, peer_id, read_at FROM federated_private_messages LIMIT 0")
        .execute(pool).await.expect("Federated private message schema migration incomplete");

    sqlx::query("SELECT host_domain, invite_id, status, access_key, peer_ik, peer_sign, joined_epoch FROM federated_group_invites LIMIT 0")
        .execute(pool).await.expect("Federated group invitation schema migration incomplete");

    sqlx::query("SELECT user_id,joined_epoch FROM group_roster LIMIT 0")
        .execute(pool).await.expect("Unified group roster migration incomplete");

    // Sender keys also belong to authenticated foreign group members.
    // MySQL can expose metadata identifiers as binary-collated strings.
    // Convert both columns so SQLx receives UTF-8 text on every installation.
    let constraints: Vec<(String, String)> = sqlx::query_as(
        "SELECT DISTINCT CONVERT(TABLE_NAME USING utf8mb4), CONVERT(CONSTRAINT_NAME USING utf8mb4)
         FROM information_schema.KEY_COLUMN_USAGE
         WHERE TABLE_SCHEMA=DATABASE() AND REFERENCED_TABLE_NAME='users'
           AND TABLE_NAME IN ('group_sender_keys', 'group_sender_key_distributions')"
    ).fetch_all(pool).await.expect("Unable to inspect group identity constraints");
    for (table, constraint) in constraints {
        let table = table.replace('`', "``");
        let constraint = constraint.replace('`', "``");
        sqlx::query(&format!("ALTER TABLE `{table}` DROP FOREIGN KEY `{constraint}`"))
            .execute(pool).await.expect("Unable to enable federated Sender Key identities");
    }

    sqlx::query("SELECT last_online_at FROM users LIMIT 0")
        .execute(pool).await.expect("User online timestamp migration incomplete");

    sqlx::query("SELECT key_reset_id, password_reset_version FROM users LIMIT 0")
        .execute(pool).await.expect("Password recovery user migration incomplete");
    sqlx::query("SELECT reset_window_started_at, reset_attempts, last_reset_totp_step FROM user_totp LIMIT 0")
        .execute(pool).await.expect("Password recovery 2FA migration incomplete");
}
