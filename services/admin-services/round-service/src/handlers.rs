use std::sync::Arc;

use axum::{
    extract::{Path, State},
    response::IntoResponse,
    Json,
};
use chrono::{DateTime, NaiveDateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use admin_shared::{
    error::{AppError, AppResult},
    opt_to_utc, to_utc,
    response::{created_response, ok_response},
    security::AdminUser,
    AppState,
};

#[derive(Deserialize)]
pub struct CreateRoundRequest {
    pub name: String,
    pub round_type: String,
    pub round_order: u32,
    pub description: Option<String>,
    pub duration_minutes: Option<u32>,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
}

#[derive(Deserialize)]
pub struct UpdateRoundRequest {
    pub name: Option<String>,
    pub round_type: Option<String>,
    pub round_order: Option<u32>,
    pub description: Option<String>,
    pub duration_minutes: Option<u32>,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
}

#[derive(Deserialize)]
pub struct UpdateRoundStatusRequest {
    pub status: String,
}

#[derive(Deserialize)]
pub struct AssignRoundTeamsRequest {
    pub team_ids: Vec<u64>,
}

#[derive(Deserialize)]
pub struct UpdateRoundTeamRequest {
    pub status: Option<String>,
    pub final_rank: Option<u32>,
}

#[derive(FromRow)]
struct RoundRow {
    id: u64,
    name: String,
    round_type: String,
    round_order: u32,
    description: Option<String>,
    duration_minutes: Option<u32>,
    start_time: Option<NaiveDateTime>,
    end_time: Option<NaiveDateTime>,
    status: String,
    created_by: Option<u64>,
    created_at: NaiveDateTime,
    updated_at: NaiveDateTime,
}

#[derive(Serialize)]
pub struct RoundDto {
    pub id: u64,
    pub name: String,
    pub round_type: String,
    pub round_order: u32,
    pub description: Option<String>,
    pub duration_minutes: Option<u32>,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
    pub status: String,
    pub created_by: Option<u64>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<RoundRow> for RoundDto {
    fn from(r: RoundRow) -> Self {
        Self {
            id: r.id,
            name: r.name,
            round_type: r.round_type,
            round_order: r.round_order,
            description: r.description,
            duration_minutes: r.duration_minutes,
            start_time: opt_to_utc(r.start_time),
            end_time: opt_to_utc(r.end_time),
            status: r.status,
            created_by: r.created_by,
            created_at: to_utc(r.created_at),
            updated_at: to_utc(r.updated_at),
        }
    }
}

#[derive(FromRow)]
struct RoundTeamRow {
    team_id: u64,
    team_name: String,
    round_id: u64,
    status: String,
    final_rank: Option<u32>,
    created_at: NaiveDateTime,
    updated_at: NaiveDateTime,
}

#[derive(Serialize)]
pub struct RoundTeamDto {
    pub team_id: u64,
    pub team_name: String,
    pub round_id: u64,
    pub status: String,
    pub final_rank: Option<u32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<RoundTeamRow> for RoundTeamDto {
    fn from(r: RoundTeamRow) -> Self {
        Self {
            team_id: r.team_id,
            team_name: r.team_name,
            round_id: r.round_id,
            status: r.status,
            final_rank: r.final_rank,
            created_at: to_utc(r.created_at),
            updated_at: to_utc(r.updated_at),
        }
    }
}

#[derive(FromRow, Serialize)]
pub struct RoundScoreDto {
    pub team_id: u64,
    pub team_name: String,
    pub round_id: u64,
    pub answered_count: i64,
    pub correct_count: i64,
    pub total_score: Decimal,
    pub ungraded_count: i64,
}

#[derive(FromRow, Serialize)]
pub struct LeaderboardEntryDto {
    pub team_id: u64,
    pub team_name: String,
    pub quiz_score: Decimal,
    pub relay_score: Decimal,
    pub total_score: Decimal,
}

fn validate_round_type(rt: &str) -> Result<(), AppError> {
    match rt {
        "quiz" | "relay" => Ok(()),
        _ => Err(AppError::bad_request(
            "INVALID_ROUND_TYPE",
            "round_type chỉ nhận 'quiz' hoặc 'relay'.",
        )),
    }
}

fn validate_round_status(status: &str) -> Result<(), AppError> {
    match status {
        "draft" | "scheduled" | "running" | "finished" => Ok(()),
        _ => Err(AppError::bad_request(
            "INVALID_ROUND_STATUS",
            "status chỉ nhận 'draft', 'scheduled', 'running' hoặc 'finished'.",
        )),
    }
}

fn validate_team_round_status(status: &str) -> Result<(), AppError> {
    match status {
        "participating" | "qualified" | "eliminated" => Ok(()),
        _ => Err(AppError::bad_request(
            "INVALID_TEAM_ROUND_STATUS",
            "status chỉ nhận 'participating', 'qualified' hoặc 'eliminated'.",
        )),
    }
}

async fn fetch_round_by_id(pool: &sqlx::MySqlPool, round_id: u64) -> AppResult<RoundDto> {
    let row: Option<RoundRow> = sqlx::query_as(
        "SELECT id, name, CAST(round_type AS CHAR) AS round_type, round_order, description,
                duration_minutes, start_time, end_time, CAST(status AS CHAR) AS status,
                created_by, created_at, updated_at
         FROM rounds WHERE id = ?",
    )
    .bind(round_id)
    .fetch_optional(pool)
    .await?;

    row.map(RoundDto::from)
        .ok_or_else(|| AppError::not_found("ROUND_NOT_FOUND", "Không tìm thấy vòng thi."))
}

pub async fn list_rounds(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
) -> AppResult<impl IntoResponse> {
    let rows: Vec<RoundRow> = sqlx::query_as(
        "SELECT id, name, CAST(round_type AS CHAR) AS round_type, round_order, description,
                duration_minutes, start_time, end_time, CAST(status AS CHAR) AS status,
                created_by, created_at, updated_at
         FROM rounds ORDER BY round_order ASC",
    )
    .fetch_all(&state.pool)
    .await?;

    let rounds: Vec<RoundDto> = rows.into_iter().map(RoundDto::from).collect();
    Ok(ok_response(rounds))
}

pub async fn create_round(
    State(state): State<Arc<AppState>>,
    admin: AdminUser,
    Json(payload): Json<CreateRoundRequest>,
) -> AppResult<impl IntoResponse> {
    let name = payload.name.trim();
    if name.is_empty() || name.len() > 100 {
        return Err(AppError::bad_request(
            "INVALID_ROUND_NAME",
            "Tên vòng thi phải từ 1 đến 100 ký tự.",
        ));
    }
    validate_round_type(&payload.round_type)?;

    if let (Some(st), Some(et)) = (payload.start_time, payload.end_time) {
        if et <= st {
            return Err(AppError::bad_request(
                "INVALID_TIME_RANGE",
                "end_time phải lớn hơn start_time.",
            ));
        }
    }

    let res = sqlx::query(
        "INSERT INTO rounds (name, round_type, round_order, description, duration_minutes, start_time, end_time, created_by)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(name)
    .bind(&payload.round_type)
    .bind(payload.round_order)
    .bind(payload.description)
    .bind(payload.duration_minutes)
    .bind(payload.start_time.map(|dt| dt.naive_utc()))
    .bind(payload.end_time.map(|dt| dt.naive_utc()))
    .bind(admin.id)
    .execute(&state.pool)
    .await?;

    let round = fetch_round_by_id(&state.pool, res.last_insert_id()).await?;
    Ok(created_response(round))
}

pub async fn get_round(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(round_id): Path<u64>,
) -> AppResult<impl IntoResponse> {
    let round = fetch_round_by_id(&state.pool, round_id).await?;
    Ok(ok_response(round))
}

pub async fn update_round(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(round_id): Path<u64>,
    Json(payload): Json<UpdateRoundRequest>,
) -> AppResult<impl IntoResponse> {
    let current = fetch_round_by_id(&state.pool, round_id).await?;

    let name = match payload.name {
        Some(n) => {
            let t = n.trim().to_string();
            if t.is_empty() || t.len() > 100 {
                return Err(AppError::bad_request(
                    "INVALID_ROUND_NAME",
                    "Tên vòng thi phải từ 1 đến 100 ký tự.",
                ));
            }
            t
        }
        None => current.name,
    };

    let round_type = match payload.round_type {
        Some(rt) => {
            validate_round_type(&rt)?;
            rt
        }
        None => current.round_type,
    };

    let round_order = payload.round_order.unwrap_or(current.round_order);
    let description = payload.description.or(current.description);
    let duration_minutes = payload.duration_minutes.or(current.duration_minutes);
    let start_time = payload.start_time.or(current.start_time);
    let end_time = payload.end_time.or(current.end_time);

    if let (Some(st), Some(et)) = (start_time, end_time) {
        if et <= st {
            return Err(AppError::bad_request(
                "INVALID_TIME_RANGE",
                "end_time phải lớn hơn start_time.",
            ));
        }
    }

    sqlx::query(
        "UPDATE rounds
         SET name = ?, round_type = ?, round_order = ?, description = ?,
             duration_minutes = ?, start_time = ?, end_time = ?
         WHERE id = ?",
    )
    .bind(name)
    .bind(round_type)
    .bind(round_order)
    .bind(description)
    .bind(duration_minutes)
    .bind(start_time.map(|dt| dt.naive_utc()))
    .bind(end_time.map(|dt| dt.naive_utc()))
    .bind(round_id)
    .execute(&state.pool)
    .await?;

    let updated = fetch_round_by_id(&state.pool, round_id).await?;
    Ok(ok_response(updated))
}

pub async fn update_round_status(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(round_id): Path<u64>,
    Json(payload): Json<UpdateRoundStatusRequest>,
) -> AppResult<impl IntoResponse> {
    validate_round_status(&payload.status)?;

    let res = sqlx::query("UPDATE rounds SET status = ? WHERE id = ?")
        .bind(&payload.status)
        .bind(round_id)
        .execute(&state.pool)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found("ROUND_NOT_FOUND", "Không tìm thấy vòng thi."));
    }

    let updated = fetch_round_by_id(&state.pool, round_id).await?;
    Ok(ok_response(updated))
}

pub async fn delete_round(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(round_id): Path<u64>,
) -> AppResult<impl IntoResponse> {
    let res = sqlx::query("DELETE FROM rounds WHERE id = ?")
        .bind(round_id)
        .execute(&state.pool)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found("ROUND_NOT_FOUND", "Không tìm thấy vòng thi."));
    }

    Ok(ok_response(serde_json::json!({ "deleted_id": round_id })))
}

pub async fn list_round_teams(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(round_id): Path<u64>,
) -> AppResult<impl IntoResponse> {
    let _ = fetch_round_by_id(&state.pool, round_id).await?;

    let rows: Vec<RoundTeamRow> = sqlx::query_as(
        "SELECT tr.team_id, t.name AS team_name, tr.round_id,
                CAST(tr.status AS CHAR) AS status, tr.final_rank,
                tr.created_at, tr.updated_at
         FROM team_rounds tr
         INNER JOIN teams t ON t.id = tr.team_id
         WHERE tr.round_id = ?
         ORDER BY COALESCE(tr.final_rank, 999999) ASC, tr.team_id ASC",
    )
    .bind(round_id)
    .fetch_all(&state.pool)
    .await?;

    let teams: Vec<RoundTeamDto> = rows.into_iter().map(RoundTeamDto::from).collect();
    Ok(ok_response(teams))
}

pub async fn assign_round_teams(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(round_id): Path<u64>,
    Json(payload): Json<AssignRoundTeamsRequest>,
) -> AppResult<impl IntoResponse> {
    if payload.team_ids.is_empty() {
        return Err(AppError::bad_request(
            "EMPTY_TEAM_IDS",
            "Danh sách team_ids không được rỗng.",
        ));
    }
    let _ = fetch_round_by_id(&state.pool, round_id).await?;

    let mut tx = state.pool.begin().await?;
    for team_id in &payload.team_ids {
        sqlx::query(
            "INSERT INTO team_rounds (team_id, round_id, status)
             VALUES (?, ?, 'participating')
             ON DUPLICATE KEY UPDATE updated_at = updated_at",
        )
        .bind(team_id)
        .bind(round_id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;

    let rows: Vec<RoundTeamRow> = sqlx::query_as(
        "SELECT tr.team_id, t.name AS team_name, tr.round_id,
                CAST(tr.status AS CHAR) AS status, tr.final_rank,
                tr.created_at, tr.updated_at
         FROM team_rounds tr
         INNER JOIN teams t ON t.id = tr.team_id
         WHERE tr.round_id = ?
         ORDER BY tr.team_id ASC",
    )
    .bind(round_id)
    .fetch_all(&state.pool)
    .await?;

    let teams: Vec<RoundTeamDto> = rows.into_iter().map(RoundTeamDto::from).collect();
    Ok(created_response(teams))
}

pub async fn update_round_team(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path((round_id, team_id)): Path<(u64, u64)>,
    Json(payload): Json<UpdateRoundTeamRequest>,
) -> AppResult<impl IntoResponse> {
    let existing: Option<(String, Option<u32>)> = sqlx::query_as(
        "SELECT CAST(status AS CHAR), final_rank FROM team_rounds WHERE round_id = ? AND team_id = ?",
    )
    .bind(round_id)
    .bind(team_id)
    .fetch_optional(&state.pool)
    .await?;

    let Some((cur_status, cur_rank)) = existing else {
        return Err(AppError::not_found(
            "TEAM_ROUND_NOT_FOUND",
            "Đội không nằm trong vòng thi này.",
        ));
    };

    let new_status = match payload.status {
        Some(s) => {
            validate_team_round_status(&s)?;
            s
        }
        None => cur_status,
    };
    let new_rank = payload.final_rank.or(cur_rank);

    sqlx::query(
        "UPDATE team_rounds SET status = ?, final_rank = ? WHERE round_id = ? AND team_id = ?",
    )
    .bind(new_status)
    .bind(new_rank)
    .bind(round_id)
    .bind(team_id)
    .execute(&state.pool)
    .await?;

    let row: RoundTeamRow = sqlx::query_as(
        "SELECT tr.team_id, t.name AS team_name, tr.round_id,
                CAST(tr.status AS CHAR) AS status, tr.final_rank,
                tr.created_at, tr.updated_at
         FROM team_rounds tr
         INNER JOIN teams t ON t.id = tr.team_id
         WHERE tr.round_id = ? AND tr.team_id = ?",
    )
    .bind(round_id)
    .bind(team_id)
    .fetch_one(&state.pool)
    .await?;

    Ok(ok_response(RoundTeamDto::from(row)))
}

pub async fn remove_round_team(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path((round_id, team_id)): Path<(u64, u64)>,
) -> AppResult<impl IntoResponse> {
    let res = sqlx::query("DELETE FROM team_rounds WHERE round_id = ? AND team_id = ?")
        .bind(round_id)
        .bind(team_id)
        .execute(&state.pool)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found(
            "TEAM_ROUND_NOT_FOUND",
            "Đội không nằm trong vòng thi này.",
        ));
    }

    Ok(ok_response(serde_json::json!({
        "round_id": round_id,
        "team_id": team_id,
        "removed": true
    })))
}

pub async fn get_round_scores(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(round_id): Path<u64>,
) -> AppResult<impl IntoResponse> {
    let _ = fetch_round_by_id(&state.pool, round_id).await?;

    let scores: Vec<RoundScoreDto> = sqlx::query_as(
        "SELECT tr.team_id,
                t.name AS team_name,
                tr.round_id,
                CAST(COALESCE(v.answered_count, 0) AS SIGNED) AS answered_count,
                CAST(COALESCE(v.correct_count, 0) AS SIGNED) AS correct_count,
                COALESCE(v.total_score, 0.00) AS total_score,
                CAST(COALESCE(v.ungraded_count, 0) AS SIGNED) AS ungraded_count
         FROM team_rounds tr
         INNER JOIN teams t ON t.id = tr.team_id
         LEFT JOIN v_team_round_scores v ON v.team_id = tr.team_id AND v.round_id = tr.round_id
         WHERE tr.round_id = ?
         ORDER BY total_score DESC, tr.team_id ASC",
    )
    .bind(round_id)
    .fetch_all(&state.pool)
    .await?;

    Ok(ok_response(scores))
}

pub async fn get_leaderboard(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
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

