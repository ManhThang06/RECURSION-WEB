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
            "/rounds",
            get(handlers::list_rounds).post(handlers::create_round),
        )
        .route(
            "/rounds/{round_id}",
            get(handlers::get_round)
                .patch(handlers::update_round)
                .delete(handlers::delete_round),
        )
        .route(
            "/rounds/{round_id}/status",
            patch(handlers::update_round_status),
        )
        .route(
            "/rounds/{round_id}/teams",
            get(handlers::list_round_teams).post(handlers::assign_round_teams),
        )
        .route(
            "/rounds/{round_id}/teams/{team_id}",
            patch(handlers::update_round_team).delete(handlers::remove_round_team),
        )
        .route(
            "/rounds/{round_id}/scores",
            get(handlers::get_round_scores),
        )
        .route("/leaderboard", get(handlers::get_leaderboard))
}
