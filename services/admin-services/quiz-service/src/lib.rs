pub mod handlers;

use std::sync::Arc;

use axum::{
    routing::{get, patch},
    Router,
};

use admin_shared::AppState;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/rounds/{round_id}/questions",
            get(handlers::list_questions).post(handlers::create_question),
        )
        .route(
            "/questions/{question_id}",
            patch(handlers::update_question).delete(handlers::delete_question),
        )
        .route(
            "/rounds/{round_id}/submissions",
            get(handlers::list_submissions),
        )
        .route(
            "/submissions/{submission_id}/grade",
            patch(handlers::grade_submission),
        )
}
