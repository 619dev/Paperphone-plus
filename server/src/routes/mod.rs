use std::sync::Arc;
use axum::Router;

pub mod home;
pub mod federation;
pub mod federated_contacts;
mod federated_groups;
pub mod federated_group_chat;
pub mod auth;
mod key_repair;
mod password_recovery;
pub mod users;
pub mod friends;
pub mod groups;
pub mod messages;
pub mod upload;
pub mod files;
pub mod moments;
pub mod timeline;
pub mod calls;
pub mod push;
pub mod stickers;
pub mod totp;
pub mod sessions;
pub mod tags;
pub mod report;
pub mod admin;
pub mod push_relay;

use crate::AppState;

pub fn api_router() -> Router<Arc<AppState>> {
    Router::new()
        .nest("/auth", auth::router())
        .nest("/users", users::router())
        .nest("/friends", friends::router())
        .nest("/federated-contacts", federated_contacts::api())
        .nest("/federated-group-invites", federated_groups::api())
        .nest("/groups", groups::router())
        .nest("/messages", messages::router())
        .nest("/upload", upload::router())
        .nest("/files", files::router())
        .nest("/moments", moments::router())
        .nest("/timeline", timeline::router())
        .route("/federation/sources", axum::routing::get(federation::sources))
        .route("/federation/timeline", axum::routing::get(federation::remote_timeline))
        .nest("/calls", calls::router())
        .nest("/push", push::router())
        .nest("/stickers", stickers::router())
        .nest("/totp", totp::router())
        .nest("/sessions", sessions::router())
        .nest("/tags", tags::router())
        .nest("/report", report::router())
        .nest("/push-relay", push_relay::router())
}
