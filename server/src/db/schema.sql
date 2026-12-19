-- PaperPhonePlus IM — Database Schema
-- MySQL 8.0+  |  utf8mb4  |  InnoDB
--
-- Auto-executed on server startup via sqlx.
-- CREATE TABLE IF NOT EXISTS ensures idempotency.

-- ── Users ─────────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS users (
  id          VARCHAR(36)   PRIMARY KEY,
  username    VARCHAR(64)   NOT NULL UNIQUE,
  nickname    VARCHAR(128)  NOT NULL,
  avatar      VARCHAR(512)  DEFAULT NULL,
  password    VARCHAR(255)  NOT NULL,
  ik_pub      TEXT          NOT NULL,
  spk_pub     TEXT          NOT NULL,
  spk_sig     TEXT          NOT NULL,
  kem_pub     TEXT          NOT NULL,
  created_at  DATETIME      NOT NULL DEFAULT CURRENT_TIMESTAMP,
  last_seen   DATETIME      NOT NULL DEFAULT CURRENT_TIMESTAMP,
  is_online   TINYINT(1)    NOT NULL DEFAULT 0,
  INDEX idx_username (username)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── One-Time PreKeys (X3DH OPKs) ─────────────────────────────────────────
CREATE TABLE IF NOT EXISTS prekeys (
  id          INT UNSIGNED    AUTO_INCREMENT PRIMARY KEY,
  user_id     VARCHAR(36)     NOT NULL,
  key_id      INT             NOT NULL,
  opk_pub     TEXT            NOT NULL,
  used        TINYINT(1)      NOT NULL DEFAULT 0,
  FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
  INDEX idx_user_unused (user_id, used)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── Friendships ───────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS friends (
  id          INT UNSIGNED    AUTO_INCREMENT PRIMARY KEY,
  user_id     VARCHAR(36)     NOT NULL,
  friend_id   VARCHAR(36)     NOT NULL,
  status      ENUM('pending','accepted','blocked') NOT NULL DEFAULT 'pending',
  auto_delete INT             NOT NULL DEFAULT 604800,
  remark      VARCHAR(128)    DEFAULT NULL,
  message     VARCHAR(512)    DEFAULT NULL,
  created_at  DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE KEY uk_pair (user_id, friend_id),
  FOREIGN KEY (user_id)   REFERENCES users(id) ON DELETE CASCADE,
  FOREIGN KEY (friend_id) REFERENCES users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── Groups ────────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS `groups` (
  id          VARCHAR(36)   PRIMARY KEY,
  name        VARCHAR(128)  NOT NULL,
  avatar      VARCHAR(512)  DEFAULT NULL,
  owner_id    VARCHAR(36)   NOT NULL,
  notice      TEXT          DEFAULT NULL,
  auto_delete INT           NOT NULL DEFAULT 604800,
  created_at  DATETIME      NOT NULL DEFAULT CURRENT_TIMESTAMP,
  FOREIGN KEY (owner_id) REFERENCES users(id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── Group Members ─────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS group_members (
  group_id    VARCHAR(36)   NOT NULL,
  user_id     VARCHAR(36)   NOT NULL,
  role        ENUM('owner','admin','member') NOT NULL DEFAULT 'member',
  muted       TINYINT(1)    NOT NULL DEFAULT 0,
  joined_at   DATETIME      NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (group_id, user_id),
  FOREIGN KEY (group_id) REFERENCES `groups`(id) ON DELETE CASCADE,
  FOREIGN KEY (user_id)  REFERENCES users(id)    ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── Messages ──────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS messages (
  id          VARCHAR(36)   PRIMARY KEY,
  type        ENUM('private','group') NOT NULL,
  from_id     VARCHAR(36)   NOT NULL,
  to_id       VARCHAR(36)   NOT NULL,
  ciphertext  LONGTEXT      NOT NULL,
  header      TEXT          DEFAULT NULL,
  self_ciphertext LONGTEXT  DEFAULT NULL,
  self_header TEXT          DEFAULT NULL,
  msg_type    ENUM('text','image','file','voice','video_call','system','sticker','video') NOT NULL DEFAULT 'text',
  nonce       TEXT          DEFAULT NULL,
  sender_key_version INT    DEFAULT NULL,
  created_at  DATETIME      NOT NULL DEFAULT CURRENT_TIMESTAMP,
  delivered   TINYINT(1)    NOT NULL DEFAULT 0,
  read_at     DATETIME      DEFAULT NULL,
  server_seq  BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
  client_msg_id VARCHAR(64) DEFAULT NULL,
  UNIQUE KEY uk_message_server_seq (server_seq),
  UNIQUE KEY uk_sender_client_msg (from_id, client_msg_id),
  INDEX idx_to_undelivered (to_id, delivered, created_at)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── Moments (朋友圈) ──────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS moments (
  id          BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  user_id     VARCHAR(36)   NOT NULL,
  text_content VARCHAR(1024) NOT NULL DEFAULT '',
  visibility  ENUM('public','whitelist','blacklist') NOT NULL DEFAULT 'public',
  created_at  DATETIME      NOT NULL DEFAULT CURRENT_TIMESTAMP,
  INDEX idx_user_id (user_id),
  INDEX idx_created_at (created_at),
  FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── Moment Images ─────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS moment_images (
  id          BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  moment_id   BIGINT UNSIGNED NOT NULL,
  url         TEXT            NOT NULL,
  sort_order  TINYINT UNSIGNED NOT NULL DEFAULT 0,
  INDEX idx_moment_id (moment_id),
  FOREIGN KEY (moment_id) REFERENCES moments(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── Moment Videos ─────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS moment_videos (
  id          BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  moment_id   BIGINT UNSIGNED NOT NULL,
  url         TEXT            NOT NULL,
  thumbnail   TEXT            DEFAULT NULL,
  duration    SMALLINT UNSIGNED NOT NULL DEFAULT 0,
  INDEX idx_moment_id (moment_id),
  FOREIGN KEY (moment_id) REFERENCES moments(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── Moment Likes ──────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS moment_likes (
  id          BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  moment_id   BIGINT UNSIGNED NOT NULL,
  user_id     VARCHAR(36)     NOT NULL,
  created_at  DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE KEY uniq_like (moment_id, user_id),
  FOREIGN KEY (moment_id) REFERENCES moments(id)  ON DELETE CASCADE,
  FOREIGN KEY (user_id)   REFERENCES users(id)    ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── Moment Comments ───────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS moment_comments (
  id          BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  moment_id   BIGINT UNSIGNED NOT NULL,
  user_id     VARCHAR(36)     NOT NULL,
  text_content VARCHAR(512)   NOT NULL,
  created_at  DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  INDEX idx_moment_id (moment_id),
  FOREIGN KEY (moment_id) REFERENCES moments(id) ON DELETE CASCADE,
  FOREIGN KEY (user_id)   REFERENCES users(id)   ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── Sessions (Login Device Tracking) ─────────────────────────────────────
CREATE TABLE IF NOT EXISTS sessions (
  id           VARCHAR(36)   PRIMARY KEY,
  user_id      VARCHAR(36)   NOT NULL,
  device_name  VARCHAR(128)  DEFAULT NULL,
  device_type  VARCHAR(16)   DEFAULT NULL,
  os           VARCHAR(64)   DEFAULT NULL,
  browser      VARCHAR(64)   DEFAULT NULL,
  ip_address   VARCHAR(45)   DEFAULT NULL,
  last_active  DATETIME      NOT NULL DEFAULT CURRENT_TIMESTAMP,
  created_at   DATETIME      NOT NULL DEFAULT CURRENT_TIMESTAMP,
  revoked      TINYINT(1)    NOT NULL DEFAULT 0,
  refresh_token_hash CHAR(64) DEFAULT NULL,
  refresh_expires_at DATETIME DEFAULT NULL,
  FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
  INDEX idx_sess_user (user_id, revoked)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── Reliability migrations for existing installations ───────────────────
ALTER TABLE messages ADD COLUMN server_seq BIGINT UNSIGNED NOT NULL AUTO_INCREMENT, ADD UNIQUE KEY uk_message_server_seq (server_seq);
ALTER TABLE messages ADD COLUMN client_msg_id VARCHAR(64) DEFAULT NULL, ADD UNIQUE KEY uk_sender_client_msg (from_id, client_msg_id);
ALTER TABLE sessions ADD COLUMN refresh_token_hash CHAR(64) DEFAULT NULL;
ALTER TABLE sessions ADD COLUMN refresh_expires_at DATETIME DEFAULT NULL;

-- ── Friend Tags ──────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS friend_tags (
  id          BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  user_id     VARCHAR(36)   NOT NULL,
  name        VARCHAR(32)   NOT NULL,
  color       VARCHAR(7)    DEFAULT '#2196F3',
  created_at  DATETIME      NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE KEY uk_user_tag (user_id, name),
  FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
  INDEX idx_ft_user (user_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── Friend Tag Assignments (many-to-many) ────────────────────────────────
CREATE TABLE IF NOT EXISTS friend_tag_assignments (
  tag_id      BIGINT UNSIGNED NOT NULL,
  friend_id   VARCHAR(36)     NOT NULL,
  PRIMARY KEY (tag_id, friend_id),
  FOREIGN KEY (tag_id)    REFERENCES friend_tags(id) ON DELETE CASCADE,
  FOREIGN KEY (friend_id) REFERENCES users(id)       ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── Moment Visibility Rules ──────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS moment_visibility (
  moment_id   BIGINT UNSIGNED NOT NULL,
  type        ENUM('whitelist','blacklist') NOT NULL,
  target_type ENUM('tag','user') NOT NULL,
  target_id   VARCHAR(36) NOT NULL,
  PRIMARY KEY (moment_id, target_type, target_id),
  FOREIGN KEY (moment_id) REFERENCES moments(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── TOTP Two-Factor Authentication ───────────────────────────────────────
CREATE TABLE IF NOT EXISTS user_totp (
  user_id         VARCHAR(36)   PRIMARY KEY,
  totp_secret     VARCHAR(64)   NOT NULL,
  recovery_codes  TEXT          DEFAULT NULL,
  enabled         TINYINT(1)    NOT NULL DEFAULT 0,
  created_at      DATETIME      NOT NULL DEFAULT CURRENT_TIMESTAMP,
  FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── Moment Privacy (user-level moments visibility) ──────────────────────
CREATE TABLE IF NOT EXISTS moment_privacy (
  user_id     VARCHAR(36)   NOT NULL,
  target_id   VARCHAR(36)   NOT NULL,
  hide_their  TINYINT(1)    NOT NULL DEFAULT 0,
  hide_mine   TINYINT(1)    NOT NULL DEFAULT 0,
  PRIMARY KEY (user_id, target_id),
  FOREIGN KEY (user_id)   REFERENCES users(id) ON DELETE CASCADE,
  FOREIGN KEY (target_id) REFERENCES users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── Timeline (public posts, Xiaohongshu-style) ──────────────────────────
CREATE TABLE IF NOT EXISTS timeline_posts (
  id            BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  user_id       VARCHAR(36)     NOT NULL,
  text_content  VARCHAR(2000)   NOT NULL DEFAULT '',
  is_anonymous  TINYINT(1)      NOT NULL DEFAULT 0,
  created_at    DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  INDEX idx_tl_created (created_at),
  FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS timeline_media (
  id          BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  post_id     BIGINT UNSIGNED NOT NULL,
  url         TEXT            NOT NULL,
  media_type  ENUM('image','video') NOT NULL DEFAULT 'image',
  thumbnail   TEXT            DEFAULT NULL,
  duration    SMALLINT UNSIGNED NOT NULL DEFAULT 0,
  sort_order  TINYINT UNSIGNED NOT NULL DEFAULT 0,
  INDEX idx_tl_media_post (post_id),
  FOREIGN KEY (post_id) REFERENCES timeline_posts(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS timeline_likes (
  id          BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  post_id     BIGINT UNSIGNED NOT NULL,
  user_id     VARCHAR(36)     NOT NULL,
  created_at  DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE KEY uniq_tl_like (post_id, user_id),
  FOREIGN KEY (post_id) REFERENCES timeline_posts(id) ON DELETE CASCADE,
  FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS timeline_comments (
  id            BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  post_id       BIGINT UNSIGNED NOT NULL,
  user_id       VARCHAR(36)     NOT NULL,
  is_anonymous  TINYINT(1)      NOT NULL DEFAULT 0,
  text_content  VARCHAR(512)    NOT NULL,
  created_at    DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  INDEX idx_tl_comment_post (post_id),
  FOREIGN KEY (post_id) REFERENCES timeline_posts(id) ON DELETE CASCADE,
  FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── Group Invites (QR code invite links with expiration) ─────────────────
CREATE TABLE IF NOT EXISTS group_invites (
  id          VARCHAR(36)   PRIMARY KEY,
  group_id    VARCHAR(36)   NOT NULL,
  created_by  VARCHAR(36)   NOT NULL,
  expires_at  DATETIME      NOT NULL,
  created_at  DATETIME      NOT NULL DEFAULT CURRENT_TIMESTAMP,
  FOREIGN KEY (group_id)   REFERENCES `groups`(id) ON DELETE CASCADE,
  FOREIGN KEY (created_by) REFERENCES users(id)    ON DELETE CASCADE,
  INDEX idx_gi_group (group_id),
  INDEX idx_gi_expires (expires_at)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── Migrations (idempotent) ─────────────────────────────────────────────
-- These ALTER statements may fail with "Duplicate column name" if already applied;
-- the schema runner ignores such errors.
ALTER TABLE friends ADD COLUMN remark VARCHAR(128) DEFAULT NULL AFTER auto_delete;
ALTER TABLE friends ADD COLUMN message VARCHAR(512) DEFAULT NULL AFTER remark;

-- ── FCM Tokens (Capacitor native push via Firebase Cloud Messaging) ──────
CREATE TABLE IF NOT EXISTS fcm_tokens (
  id          BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  user_id     VARCHAR(36)     NOT NULL,
  fcm_token   TEXT            NOT NULL,
  platform    VARCHAR(16)     DEFAULT 'android',
  created_at  DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at  DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  UNIQUE KEY uk_fcm_token (user_id, fcm_token(512)),
  FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
  INDEX idx_fcm_user (user_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── ntfy Subscriptions (push via ntfy.sh for Chinese Android without GMS) ──
CREATE TABLE IF NOT EXISTS ntfy_subscriptions (
  id          BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  user_id     VARCHAR(36)     NOT NULL,
  ntfy_topic  VARCHAR(64)     NOT NULL,
  platform    VARCHAR(16)     DEFAULT 'android',
  created_at  DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE KEY uk_ntfy (user_id, ntfy_topic),
  FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
  INDEX idx_ntfy_user (user_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── Content Reports (UGC moderation) ────────────────────────────────────
CREATE TABLE IF NOT EXISTS reports (
  id            BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  reporter_id   VARCHAR(36)     NOT NULL,
  target_type   VARCHAR(32)     NOT NULL,
  target_id     VARCHAR(64)     NOT NULL,
  reason        VARCHAR(64)     NOT NULL,
  detail        TEXT            DEFAULT NULL,
  status        ENUM('pending','reviewed','dismissed') NOT NULL DEFAULT 'pending',
  created_at    DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  FOREIGN KEY (reporter_id) REFERENCES users(id) ON DELETE CASCADE,
  INDEX idx_report_status (status, created_at),
  INDEX idx_report_target (target_type, target_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── User Blocks ─────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS user_blocks (
  id            BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  user_id       VARCHAR(36)     NOT NULL,
  blocked_id    VARCHAR(36)     NOT NULL,
  created_at    DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE KEY uk_block (user_id, blocked_id),
  FOREIGN KEY (user_id)    REFERENCES users(id) ON DELETE CASCADE,
  FOREIGN KEY (blocked_id) REFERENCES users(id) ON DELETE CASCADE,
  INDEX idx_block_user (user_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── APNS Tokens (iOS native push via Apple Push Notification Service) ────
CREATE TABLE IF NOT EXISTS apns_tokens (
  id          BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  user_id     VARCHAR(36)     NOT NULL,
  apns_token  VARCHAR(255)    NOT NULL,
  platform    VARCHAR(16)     DEFAULT 'ios',
  created_at  DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at  DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  UNIQUE KEY uk_apns_token (user_id, apns_token),
  FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
  INDEX idx_apns_user (user_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ── Group Encryption (Sender Keys for E2E encrypted groups) ─────────────
ALTER TABLE `groups` ADD COLUMN encrypted TINYINT(1) NOT NULL DEFAULT 0;

-- Each member's sender key for an encrypted group (public metadata)
CREATE TABLE IF NOT EXISTS group_sender_keys (
  group_id      VARCHAR(36)     NOT NULL,
  user_id       VARCHAR(36)     NOT NULL,
  key_version   INT UNSIGNED    NOT NULL DEFAULT 1,
  created_at    DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (group_id, user_id),
  FOREIGN KEY (group_id) REFERENCES `groups`(id) ON DELETE CASCADE,
  FOREIGN KEY (user_id)  REFERENCES users(id)    ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Per-recipient encrypted sender key distributions (1:1 encrypted via ECDH)
CREATE TABLE IF NOT EXISTS group_sender_key_distributions (
  id            BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  group_id      VARCHAR(36)     NOT NULL,
  from_id       VARCHAR(36)     NOT NULL,
  to_id         VARCHAR(36)     NOT NULL,
  encrypted_key TEXT            NOT NULL,
  header        TEXT            NOT NULL,
  key_version   INT UNSIGNED    NOT NULL DEFAULT 1,
  created_at    DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE KEY uk_gskd (group_id, from_id, to_id, key_version),
  INDEX idx_gskd_to (to_id, group_id),
  FOREIGN KEY (group_id) REFERENCES `groups`(id) ON DELETE CASCADE,
  FOREIGN KEY (from_id)  REFERENCES users(id)    ON DELETE CASCADE,
  FOREIGN KEY (to_id)    REFERENCES users(id)    ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Signed group protocol: membership epochs are also sender-key versions.
ALTER TABLE `groups` ADD COLUMN key_epoch INT UNSIGNED NOT NULL DEFAULT 1;
ALTER TABLE group_members ADD COLUMN joined_epoch INT UNSIGNED NOT NULL DEFAULT 0;
ALTER TABLE messages MODIFY msg_type ENUM('text','image','file','voice','system','sticker','video','identity_verification') NOT NULL DEFAULT 'text';
ALTER TABLE `groups` ADD COLUMN signed_protocol TINYINT(1) NOT NULL DEFAULT 0;
DELETE sk FROM group_sender_keys sk JOIN `groups` g ON g.id=sk.group_id WHERE g.signed_protocol=0;
UPDATE `groups` SET encrypted=1, key_epoch=key_epoch+1, signed_protocol=1 WHERE signed_protocol=0;

-- Serialize message allocation/commit so a global cursor cannot skip a lower
-- AUTO_INCREMENT sequence still uncommitted by a concurrent sender.
CREATE TABLE IF NOT EXISTS message_sync_barrier (id TINYINT UNSIGNED PRIMARY KEY) ENGINE=InnoDB;
INSERT IGNORE INTO message_sync_barrier (id) VALUES (1);

ALTER TABLE messages ADD INDEX idx_group_history (type,to_id,server_seq);

-- ── Bark Subscriptions (iOS notification through a user-selected Bark app) ──
CREATE TABLE IF NOT EXISTS bark_subscriptions (
  id          BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  user_id     VARCHAR(36)     NOT NULL,
  endpoint    VARCHAR(1024)   NOT NULL,
  platform    VARCHAR(16)     DEFAULT 'ios',
  created_at  DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at  DATETIME        NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  UNIQUE KEY uk_bark_user (user_id),
  FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
  INDEX idx_bark_user (user_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Account inactivity settings for new and existing installations.
ALTER TABLE users ADD COLUMN inactivity_months TINYINT UNSIGNED NOT NULL DEFAULT 12
  CHECK (inactivity_months IN (3, 6, 12, 24, 36));
ALTER TABLE users ADD COLUMN last_login_at DATETIME DEFAULT NULL;
ALTER TABLE users ADD COLUMN last_online_at DATETIME DEFAULT NULL;

-- Use historical activity as the initial reference when a login timestamp was not recorded.
UPDATE users u
LEFT JOIN (SELECT user_id, MAX(last_active) AS last_active FROM sessions GROUP BY user_id) s
  ON s.user_id = u.id
SET u.last_login_at = GREATEST(u.created_at, u.last_seen, COALESCE(s.last_active, u.created_at))
WHERE u.last_login_at IS NULL;

-- Password recovery is limited per enrolled account and cannot reuse a reset code.
ALTER TABLE users ADD COLUMN key_reset_id VARCHAR(36) DEFAULT NULL;
ALTER TABLE users ADD COLUMN password_reset_version INT UNSIGNED NOT NULL DEFAULT 0;
ALTER TABLE user_totp ADD COLUMN reset_window_started_at DATETIME DEFAULT NULL;
ALTER TABLE user_totp ADD COLUMN reset_attempts TINYINT UNSIGNED NOT NULL DEFAULT 0;
ALTER TABLE user_totp ADD COLUMN last_reset_totp_step BIGINT UNSIGNED DEFAULT NULL;

CREATE TABLE IF NOT EXISTS federation_timeline_servers (
  domain VARCHAR(253) CHARACTER SET ascii COLLATE ascii_general_ci PRIMARY KEY,
  enabled TINYINT(1) NOT NULL
) ENGINE=InnoDB;

ALTER TABLE timeline_posts ADD COLUMN federate TINYINT(1) NOT NULL DEFAULT 0;
ALTER TABLE timeline_posts ADD INDEX idx_timeline_federation (federate, id);

CREATE TABLE IF NOT EXISTS federated_contacts (
  request_id CHAR(36) CHARACTER SET ascii NOT NULL,
  local_id VARCHAR(36) NOT NULL,
  peer_domain VARCHAR(253) CHARACTER SET ascii NOT NULL,
  peer_id CHAR(36) CHARACTER SET ascii NOT NULL,
  peer_username VARCHAR(64) NOT NULL,
  direction ENUM('incoming','outgoing') NOT NULL,
  status ENUM('pending','accepted','deleted') NOT NULL DEFAULT 'pending',
  message VARCHAR(512),
  created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (peer_domain, request_id),
  INDEX idx_federated_contact_pair (local_id, peer_domain, peer_id, status),
  FOREIGN KEY (local_id) REFERENCES users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS federated_contact_outbox (
  proof CHAR(64) CHARACTER SET ascii NOT NULL PRIMARY KEY,
  request_id CHAR(36) CHARACTER SET ascii NOT NULL,
  local_id VARCHAR(36) NOT NULL,
  peer_domain VARCHAR(253) CHARACTER SET ascii NOT NULL,
  payload TEXT NOT NULL,
  next_attempt DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  expires_at DATETIME NOT NULL,
  delivered BOOLEAN NOT NULL DEFAULT FALSE,
  INDEX idx_federated_outbox_retry (delivered, next_attempt),
  INDEX idx_federated_outbox_contact (peer_domain, request_id),
  FOREIGN KEY (local_id) REFERENCES users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS federated_private_messages (
  seq BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  id CHAR(36) CHARACTER SET ascii NOT NULL,
  local_id VARCHAR(36) NOT NULL,
  peer_domain VARCHAR(253) CHARACTER SET ascii NOT NULL,
  peer_id CHAR(36) CHARACTER SET ascii NOT NULL,
  outgoing BOOLEAN NOT NULL,
  ciphertext TEXT NOT NULL,
  header TEXT NOT NULL,
  created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
  UNIQUE KEY uk_federated_message (local_id, peer_domain, peer_id, outgoing, id),
  INDEX idx_federated_private_history (local_id, peer_domain, peer_id, seq),
  FOREIGN KEY (local_id) REFERENCES users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

ALTER TABLE federated_contacts ADD COLUMN remark VARCHAR(128) DEFAULT NULL;
ALTER TABLE federated_contacts ADD COLUMN auto_delete INT UNSIGNED NOT NULL DEFAULT 0;
ALTER TABLE federated_contacts ADD COLUMN timer_version BIGINT NOT NULL DEFAULT 0;
ALTER TABLE federated_private_messages ADD COLUMN read_at DATETIME(3) NULL;

CREATE TABLE IF NOT EXISTS federated_group_invites (
  host_domain VARCHAR(253) CHARACTER SET ascii NOT NULL,
  invite_id CHAR(36) CHARACTER SET ascii NOT NULL,
  group_id CHAR(36) CHARACTER SET ascii NOT NULL,
  group_name VARCHAR(128) NOT NULL,
  local_id VARCHAR(36) NOT NULL,
  peer_domain VARCHAR(253) CHARACTER SET ascii NOT NULL,
  peer_id CHAR(36) CHARACTER SET ascii NOT NULL,
  peer_username VARCHAR(64) NOT NULL,
  contact_id CHAR(36) CHARACTER SET ascii NOT NULL,
  direction ENUM('incoming','outgoing') NOT NULL,
  status ENUM('pending','accepted','cancelled') NOT NULL DEFAULT 'pending',
  expires_at BIGINT UNSIGNED NOT NULL,
  PRIMARY KEY (host_domain, invite_id),
  INDEX idx_federated_invite_user (local_id, direction, status),
  INDEX idx_federated_invite_room (group_id, local_id, direction, status),
  FOREIGN KEY (local_id) REFERENCES users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

ALTER TABLE federated_group_invites ADD COLUMN access_key CHAR(64) CHARACTER SET ascii DEFAULT NULL;
ALTER TABLE federated_group_invites ADD COLUMN peer_ik VARCHAR(128) DEFAULT NULL;
ALTER TABLE federated_group_invites ADD COLUMN peer_sign VARCHAR(128) DEFAULT NULL;
ALTER TABLE federated_group_invites ADD COLUMN joined_epoch INT UNSIGNED DEFAULT NULL;
ALTER TABLE federated_group_invites ADD INDEX idx_federated_room_access (group_id, access_key);

CREATE OR REPLACE VIEW group_roster AS
SELECT m.group_id, m.user_id, m.role, m.muted, m.joined_epoch,
       u.username, u.nickname, u.avatar, u.ik_pub, u.kem_pub, NULL AS remote_domain
FROM group_members m JOIN users u ON u.id=m.user_id
UNION ALL
SELECT CONVERT(i.group_id USING utf8mb4), CONVERT(i.invite_id USING utf8mb4),
       'member', 0, i.joined_epoch, CONCAT(i.peer_username,'@',i.peer_domain),
       CONCAT(i.peer_username,'@',i.peer_domain), NULL, i.peer_ik, i.peer_sign,
       CONVERT(i.peer_domain USING utf8mb4)
FROM federated_group_invites i
WHERE i.direction='outgoing' AND i.status='accepted' AND i.joined_epoch IS NOT NULL;

CREATE TABLE IF NOT EXISTS federated_group_qr_receipts (
  peer_domain VARCHAR(253) CHARACTER SET ascii NOT NULL,
  peer_id CHAR(36) CHARACTER SET ascii NOT NULL,
  request_id CHAR(36) CHARACTER SET ascii NOT NULL,
  group_id VARCHAR(36) NOT NULL,
  PRIMARY KEY (peer_domain, peer_id, request_id),
  FOREIGN KEY (group_id) REFERENCES `groups`(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
