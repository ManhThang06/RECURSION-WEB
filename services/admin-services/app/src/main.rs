use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::{
    extract::State,
    http::{header, HeaderValue, Method},
    response::IntoResponse,
    routing::get,
    Router,
};
use chrono::Utc;
use serde::Serialize;
use sqlx::{mysql::MySqlPoolOptions, MySqlPool};
use tokio::net::TcpListener;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use admin_shared::{
    config::AppConfig, error::AppResult, response::ok_response, seed, AppState,
};

#[derive(Serialize)]
struct HealthData {
    status: &'static str,
    service: &'static str,
    database: &'static str,
}

#[derive(Serialize)]
struct TimeData {
    utc: chrono::DateTime<Utc>,
    unix_ms: i64,
}

async fn health(State(state): State<Arc<AppState>>) -> AppResult<impl IntoResponse> {
    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.pool)
        .await?;

    Ok(ok_response(HealthData {
        status: "ok",
        service: "admin-services",
        database: "connected",
    }))
}

async fn server_time() -> impl IntoResponse {
    let now = Utc::now();
    ok_response(TimeData {
        utc: now,
        unix_ms: now.timestamp_millis(),
    })
}

async fn connect_with_retry(
    database_url: &str,
    max_connections: u32,
) -> Result<MySqlPool, sqlx::Error> {
    let mut last_err = None;
    for attempt in 1..=15 {
        match MySqlPoolOptions::new()
            .max_connections(max_connections)
            .acquire_timeout(Duration::from_secs(5))
            .connect(database_url)
            .await
        {
            Ok(pool) => return Ok(pool),
            Err(err) => {
                tracing::warn!(attempt, error = %err, "Waiting for MySQL to become ready...");
                last_err = Some(err);
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
        }
    }
    Err(last_err.expect("retry loop ran at least once"))
}

fn build_router(state: Arc<AppState>) -> Router {
    let admin_routes = Router::new()
        .route("/health", get(health))
        .route("/time", get(server_time))
        .merge(admin_auth_service::router())
        .merge(admin_team_service::router())
        .merge(admin_round_service::router())
        .merge(admin_quiz_service::router())
        .merge(admin_relay_service::router())
        .merge(admin_media_service::router(state.config.max_upload_bytes));

    let mut router = Router::new()
        .nest("/api/v1/admin", admin_routes)
        .layer(TraceLayer::new_for_http())
        .with_state(state.clone());

    if let Some(ref origin) = state.config.cors_origin {
        if let Ok(origin_val) = HeaderValue::from_str(origin) {
            let cors = CorsLayer::new()
                .allow_origin(origin_val)
                .allow_credentials(true)
                .allow_methods([
                    Method::GET,
                    Method::POST,
                    Method::PATCH,
                    Method::PUT,
                    Method::DELETE,
                    Method::OPTIONS,
                ])
                .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION, header::ACCEPT]);
            router = router.layer(cors);
        }
    }

    router
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("Shutdown signal received, stopping admin-services...");
}

#[tokio::main]
async fn main() {
    let _ = dotenvy::dotenv();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "admin_services=info,admin_shared=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = match AppConfig::from_env() {
        Ok(cfg) => cfg,
        Err(err) => {
            tracing::error!(error = %err, "Invalid configuration");
            std::process::exit(1);
        }
    };

    if let Err(err) = std::fs::create_dir_all(&config.upload_dir) {
        tracing::warn!(error = %err, dir = ?config.upload_dir, "Could not pre-create upload directory");
    }

    let pool = match connect_with_retry(&config.database_url, config.db_max_connections).await {
        Ok(p) => p,
        Err(err) => {
            tracing::error!(error = %err, "Failed to connect to MySQL database");
            std::process::exit(1);
        }
    };

    seed::seed_initial_admin(&pool, &config).await;

    let addr: SocketAddr = format!("{}:{}", config.host, config.port)
        .parse()
        .expect("HOST:PORT must form a valid SocketAddr");

    let state = Arc::new(AppState { pool, config });
    let app = build_router(state);

    tracing::info!(%addr, "admin-services listening");
    let listener = TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("server error");
}
