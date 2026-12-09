pub mod handlers;

use std::sync::Arc;

use axum::{
    routing::{get, patch, post},
    Router,
};

use admin_shared::AppState;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/rounds/{round_id}/relay/messages",
            get(handlers::list_relay_messages).post(handlers::create_relay_message),
        )
        .route(
            "/relay/messages/{message_id}",
            patch(handlers::update_relay_message).delete(handlers::delete_relay_message),
        )
        .route(
            "/rounds/{round_id}/relay/sessions",
            get(handlers::list_relay_sessions).post(handlers::create_relay_session),
        )
        .route(
            "/relay/sessions/{session_id}/start",
            post(handlers::start_relay_session),
        )
        .route(
            "/relay/sessions/{session_id}/abort",
            post(handlers::abort_relay_session),
        )
        .route(
            "/relay/sessions/{session_id}/score",
            patch(handlers::update_relay_session_score),
        )
}
