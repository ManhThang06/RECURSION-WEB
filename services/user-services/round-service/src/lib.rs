use std::sync::Arc;
use std::time::Duration;

use axum::{
    extract::{
        ws::{Message, WebSocket},
        Path, State, WebSocketUpgrade,
    },
    response::IntoResponse,
    routing::get,
    Router,
};
use chrono::{DateTime, NaiveDateTime, Utc};
use futures_util::{SinkExt, StreamExt};
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::FromRow;

use user_shared::{
    error::{AppError, AppResult},
    opt_to_utc,
    response::ok_response,
    security::StudentUser,
    AppState,
};

pub fn api_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/rounds", get(list_my_rounds))
        .route("/rounds/{round_id}", get(get_my_round))
        .route("/leaderboard", get(get_leaderboard))
}

pub fn ws_router() -> Router<Arc<AppState>> {
    Router::new().route("/rounds/{round_id}/timer", get(ws_round_timer))
}

#[derive(FromRow)]
struct StudentRoundRow {
    id: u64,
    name: String,
    round_type: String,
    round_order: u32,
    description: Option<String>,
    duration_minutes: Option<u32>,
    start_time: Option<NaiveDateTime>,
    end_time: Option<NaiveDateTime>,
    status: String,
    team_status: String,
    final_rank: Option<u32>,
}

#[derive(Serialize)]
pub struct StudentRoundDto {
    pub id: u64,
    pub name: String,
    pub round_type: String,
    pub round_order: u32,
    pub description: Option<String>,
    pub duration_minutes: Option<u32>,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
    pub status: String,
    pub team_status: String,
    pub final_rank: Option<u32>,
    pub remaining_seconds: Option<i64>,
}

#[derive(FromRow, Serialize)]
pub struct LeaderboardEntryDto {
    pub team_id: u64,
    pub team_name: String,
    pub quiz_score: Decimal,
    pub relay_score: Decimal,
    pub total_score: Decimal,
}

fn compute_remaining_seconds(
    status: &str,
    end_time: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> Option<i64> {
    if status != "running" {
        return None;
    }
    end_time.map(|et| (et - now).num_seconds().max(0))
}

impl StudentRoundRow {
    fn into_dto(self, now: DateTime<Utc>) -> StudentRoundDto {
        let start_time = opt_to_utc(self.start_time);
        let end_time = opt_to_utc(self.end_time);
        let remaining_seconds = compute_remaining_seconds(&self.status, end_time, now);
        StudentRoundDto {
            id: self.id,
            name: self.name,
            round_type: self.round_type,
            round_order: self.round_order,
            description: self.description,
            duration_minutes: self.duration_minutes,
            start_time,
            end_time,
            status: self.status,
            team_status: self.team_status,
            final_rank: self.final_rank,
            remaining_seconds,
        }
    }
}

pub async fn list_my_rounds(
    State(state): State<Arc<AppState>>,
    student: StudentUser,
) -> AppResult<impl IntoResponse> {
    let rows: Vec<StudentRoundRow> = sqlx::query_as(
        "SELECT r.id, r.name, CAST(r.round_type AS CHAR) AS round_type, r.round_order,
                r.description, r.duration_minutes, r.start_time, r.end_time,
                CAST(r.status AS CHAR) AS status,
                CAST(tr.status AS CHAR) AS team_status,
                tr.final_rank
         FROM team_rounds tr
         INNER JOIN rounds r ON r.id = tr.round_id
         WHERE tr.team_id = ? AND r.status <> 'draft'
         ORDER BY r.round_order ASC",
    )
    .bind(student.team_id)
    .fetch_all(&state.pool)
    .await?;

    let now = Utc::now();
    let rounds: Vec<StudentRoundDto> = rows.into_iter().map(|r| r.into_dto(now)).collect();
    Ok(ok_response(rounds))
}

pub async fn get_my_round(
    State(state): State<Arc<AppState>>,
    student: StudentUser,
    Path(round_id): Path<u64>,
) -> AppResult<impl IntoResponse> {
    let row: Option<StudentRoundRow> = sqlx::query_as(
        "SELECT r.id, r.name, CAST(r.round_type AS CHAR) AS round_type, r.round_order,
                r.description, r.duration_minutes, r.start_time, r.end_time,
                CAST(r.status AS CHAR) AS status,
                CAST(tr.status AS CHAR) AS team_status,
                tr.final_rank
         FROM team_rounds tr
         INNER JOIN rounds r ON r.id = tr.round_id
         WHERE tr.team_id = ? AND tr.round_id = ? AND r.status <> 'draft'",
    )
    .bind(student.team_id)
    .bind(round_id)
    .fetch_optional(&state.pool)
    .await?;

    let Some(r) = row else {
        return Err(AppError::not_found(
            "ROUND_NOT_FOUND",
            "Không tìm thấy vòng thi hoặc đội của bạn không tham gia vòng này.",
        ));
    };

    Ok(ok_response(r.into_dto(Utc::now())))
}

pub async fn get_leaderboard(
    State(state): State<Arc<AppState>>,
    _student: StudentUser,
) -> AppResult<impl IntoResponse> {
    let rows: Vec<LeaderboardEntryDto> = sqlx::query_as(
        "SELECT team_id, team_name, quiz_score, relay_score, total_score
         FROM v_leaderboard
         ORDER BY total_score DESC, team_id ASC",
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(ok_response(rows))
}

pub async fn ws_round_timer(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
    student: StudentUser,
    Path(round_id): Path<u64>,
) -> AppResult<impl IntoResponse> {
    let assigned: Option<(u64,)> =
        sqlx::query_as("SELECT round_id FROM team_rounds WHERE team_id = ? AND round_id = ?")
            .bind(student.team_id)
            .bind(round_id)
            .fetch_optional(&state.pool)
            .await?;

    if assigned.is_none() {
        return Err(AppError::forbidden(
            "TEAM_NOT_IN_ROUND",
            "Đội của bạn không có quyền theo dõi vòng thi này.",
        ));
    }

    Ok(ws.on_upgrade(move |socket| handle_timer_socket(socket, state, round_id)))
}

async fn handle_timer_socket(socket: WebSocket, state: Arc<AppState>, round_id: u64) {
    let (mut sender, mut receiver) = socket.split();
    let mut ticker = tokio::time::interval(Duration::from_secs(5));
    let mut last_status: Option<String> = None;

    loop {
        tokio::select! {
            _ = ticker.tick() => {
                let row: Result<Option<(String, Option<NaiveDateTime>, Option<NaiveDateTime>)>, sqlx::Error> =
                    sqlx::query_as(
                        "SELECT CAST(status AS CHAR), start_time, end_time FROM rounds WHERE id = ?"
                    )
                    .bind(round_id)
                    .fetch_optional(&state.pool)
                    .await;

                let Ok(Some((status, start_time, end_time))) = row else {
                    break;
                };

                let now = Utc::now();
                let start_utc = opt_to_utc(start_time);
                let end_utc = opt_to_utc(end_time);
                let remaining = compute_remaining_seconds(&status, end_utc, now);

                if let Some(ref prev) = last_status {
                    if prev != &status {
                        let changed = serde_json::json!({
                            "event": "round:status_changed",
                            "round_id": round_id,
                            "status": status,
                            "server_time": now,
                        });
                        if sender.send(Message::Text(changed.to_string().into())).await.is_err() {
                            break;
                        }
                    }
                }
                last_status = Some(status.clone());

                let sync = serde_json::json!({
                    "event": "timer:sync",
                    "round_id": round_id,
                    "status": status,
                    "start_time": start_utc,
                    "end_time": end_utc,
                    "remaining_seconds": remaining,
                    "server_time": now,
                });
                if sender.send(Message::Text(sync.to_string().into())).await.is_err() {
                    break;
                }
            }
            incoming = receiver.next() => {
                match incoming {
                    Some(Ok(Message::Ping(payload))) => {
                        if sender.send(Message::Pong(payload)).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Err(err)) => {
                        tracing::debug!(error = %err, "Timer WS closed with error");
                        break;
                    }
                    _ => {}
                }
            }
        }
    }
}
