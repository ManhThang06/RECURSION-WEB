use std::sync::Arc;

use axum::{
    extract::{Path, State},
    response::IntoResponse,
    Json,
};
use chrono::{DateTime, NaiveDateTime, Utc};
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
pub struct CreateTeamRequest {
    pub name: String,
}

#[derive(Deserialize)]
pub struct UpdateTeamRequest {
    pub name: String,
}

#[derive(FromRow)]
struct TeamSummaryRow {
    id: u64,
    name: String,
    created_by: Option<u64>,
    member_count: i64,
    created_at: NaiveDateTime,
    updated_at: NaiveDateTime,
}

#[derive(Serialize)]
pub struct TeamSummary {
    pub id: u64,
    pub name: String,
    pub created_by: Option<u64>,
    pub member_count: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<TeamSummaryRow> for TeamSummary {
    fn from(r: TeamSummaryRow) -> Self {
        Self {
            id: r.id,
            name: r.name,
            created_by: r.created_by,
            member_count: r.member_count,
            created_at: to_utc(r.created_at),
            updated_at: to_utc(r.updated_at),
        }
    }
}

#[derive(FromRow)]
struct TeamMemberRow {
    id: u64,
    mssv: String,
    full_name: String,
    is_active: i8,
    last_login_at: Option<NaiveDateTime>,
    created_at: NaiveDateTime,
}

#[derive(Serialize)]
pub struct TeamMember {
    pub id: u64,
    pub mssv: String,
    pub full_name: String,
    pub is_active: bool,
    pub last_login_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct TeamDetail {
    pub id: u64,
    pub name: String,
    pub created_by: Option<u64>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub members: Vec<TeamMember>,
}

pub async fn list_teams(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
) -> AppResult<impl IntoResponse> {
    let rows: Vec<TeamSummaryRow> = sqlx::query_as(
        "SELECT t.id, t.name, t.created_by, COUNT(s.id) AS member_count, t.created_at, t.updated_at
         FROM teams t
         LEFT JOIN students s ON s.team_id = t.id
         GROUP BY t.id
         ORDER BY t.id ASC",
    )
    .fetch_all(&state.pool)
    .await?;

    let teams: Vec<TeamSummary> = rows.into_iter().map(TeamSummary::from).collect();
    Ok(ok_response(teams))
}

pub async fn create_team(
    State(state): State<Arc<AppState>>,
    admin: AdminUser,
    Json(payload): Json<CreateTeamRequest>,
) -> AppResult<impl IntoResponse> {
    let name = payload.name.trim();
    if name.is_empty() || name.len() > 100 {
        return Err(AppError::bad_request(
            "INVALID_TEAM_NAME",
            "Tên đội phải từ 1 đến 100 ký tự.",
        ));
    }

    let result = sqlx::query("INSERT INTO teams (name, created_by) VALUES (?, ?)")
        .bind(name)
        .bind(admin.id)
        .execute(&state.pool)
        .await?;

    let id = result.last_insert_id();
    let row: TeamSummaryRow = sqlx::query_as(
        "SELECT t.id, t.name, t.created_by, 0 AS member_count, t.created_at, t.updated_at
         FROM teams t WHERE t.id = ?",
    )
    .bind(id)
    .fetch_one(&state.pool)
    .await?;

    Ok(created_response(TeamSummary::from(row)))
}

pub async fn get_team(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(team_id): Path<u64>,
) -> AppResult<impl IntoResponse> {
    let team: Option<(u64, String, Option<u64>, NaiveDateTime, NaiveDateTime)> = sqlx::query_as(
        "SELECT id, name, created_by, created_at, updated_at FROM teams WHERE id = ?",
    )
    .bind(team_id)
    .fetch_optional(&state.pool)
    .await?;

    let Some((id, name, created_by, created_at, updated_at)) = team else {
        return Err(AppError::not_found("TEAM_NOT_FOUND", "Không tìm thấy đội thi."));
    };

    let member_rows: Vec<TeamMemberRow> = sqlx::query_as(
        "SELECT id, mssv, full_name, is_active, last_login_at, created_at
         FROM students WHERE team_id = ? ORDER BY id ASC",
    )
    .bind(team_id)
    .fetch_all(&state.pool)
    .await?;

    let members = member_rows
        .into_iter()
        .map(|m| TeamMember {
            id: m.id,
            mssv: m.mssv,
            full_name: m.full_name,
            is_active: m.is_active != 0,
            last_login_at: opt_to_utc(m.last_login_at),
            created_at: to_utc(m.created_at),
        })
        .collect();

    Ok(ok_response(TeamDetail {
        id,
        name,
        created_by,
        created_at: to_utc(created_at),
        updated_at: to_utc(updated_at),
        members,
    }))
}

pub async fn update_team(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(team_id): Path<u64>,
    Json(payload): Json<UpdateTeamRequest>,
) -> AppResult<impl IntoResponse> {
    let name = payload.name.trim();
    if name.is_empty() || name.len() > 100 {
        return Err(AppError::bad_request(
            "INVALID_TEAM_NAME",
            "Tên đội phải từ 1 đến 100 ký tự.",
        ));
    }

    let res = sqlx::query("UPDATE teams SET name = ? WHERE id = ?")
        .bind(name)
        .bind(team_id)
        .execute(&state.pool)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found("TEAM_NOT_FOUND", "Không tìm thấy đội thi."));
    }

    let row: TeamSummaryRow = sqlx::query_as(
        "SELECT t.id, t.name, t.created_by, COUNT(s.id) AS member_count, t.created_at, t.updated_at
         FROM teams t
         LEFT JOIN students s ON s.team_id = t.id
         WHERE t.id = ?
         GROUP BY t.id",
    )
    .bind(team_id)
    .fetch_one(&state.pool)
    .await?;

    Ok(ok_response(TeamSummary::from(row)))
}

pub async fn delete_team(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(team_id): Path<u64>,
) -> AppResult<impl IntoResponse> {
    let res = sqlx::query("DELETE FROM teams WHERE id = ?")
        .bind(team_id)
        .execute(&state.pool)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found("TEAM_NOT_FOUND", "Không tìm thấy đội thi."));
    }

    Ok(ok_response(serde_json::json!({ "deleted_id": team_id })))
}

