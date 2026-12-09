pub mod handlers;

use std::sync::Arc;

use axum::{
    extract::DefaultBodyLimit,
    routing::{delete, post},
    Router,
};

use admin_shared::AppState;

pub fn router(max_upload_bytes: usize) -> Router<Arc<AppState>> {
    let upload_limit = max_upload_bytes + (256 * 1024);
    Router::new()
        .route(
            "/media/images",
            post(handlers::upload_image).layer(DefaultBodyLimit::max(upload_limit)),
        )
        .route("/media/images/{filename}", delete(handlers::delete_image))
}
