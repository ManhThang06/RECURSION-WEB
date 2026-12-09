pub mod students;
pub mod teams;

use std::sync::Arc;

use axum::{
    routing::{get, patch, post},
    Router,
};

use admin_shared::AppState;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/teams", get(teams::list_teams).post(teams::create_team))
        .route(
            "/teams/{team_id}",
            get(teams::get_team)
                .patch(teams::update_team)
                .delete(teams::delete_team),
        )
        .route(
            "/students",
            get(students::list_students).post(students::create_student),
        )
        .route("/students/bulk", post(students::bulk_create_students))
        .route(
            "/students/{student_id}",
            patch(students::update_student).delete(students::delete_student),
        )
}
