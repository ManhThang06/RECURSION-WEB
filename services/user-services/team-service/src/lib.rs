use std::sync::Arc;

use axum::{extract::State, response::IntoResponse, routing::get, Router};
use chrono::{DateTime, NaiveDateTime, Utc};
use serde::Serialize;
use sqlx::FromRow;

use user_shared::{
    error::{AppError, AppResult},
    response::ok_response,
    security::StudentUser,
    to_utc, AppState,
};

pub fn router() -> Router<Arc<AppState>> {
    Router::new().route("/team/me", get(get_my_team))
}

#[derive(FromRow)]
struct TeammateRow {
    id: u64,
    mssv: String,
    full_name: String,
    is_active: i8,
}

#[derive(Serialize)]
pub struct TeammateDto {
    pub id: u64,
    pub mssv: String,
    pub full_name: String,
    pub is_active: bool,
    pub is_me: bool,
}

#[derive(Serialize)]
pub struct MyTeamDto {
    pub id: u64,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub members: Vec<TeammateDto>,
}

pub async fn get_my_team(
    State(state): State<Arc<AppState>>,
    student: StudentUser,
) -> AppResult<impl IntoResponse> {
    let team: Option<(u64, String, NaiveDateTime)> =
        sqlx::query_as("SELECT id, name, created_at FROM teams WHERE id = ?")
            .bind(student.team_id)
            .fetch_optional(&state.pool)
            .await?;

    let Some((id, name, created_at)) = team else {
        return Err(AppError::not_found("TEAM_NOT_FOUND", "Không tìm thấy đội thi."));
    };

    let rows: Vec<TeammateRow> = sqlx::query_as(
        "SELECT id, mssv, full_name, is_active FROM students WHERE team_id = ? ORDER BY id ASC",
    )
    .bind(student.team_id)
    .fetch_all(&state.pool)
    .await?;

    let members = rows
        .into_iter()
        .map(|m| TeammateDto {
            id: m.id,
            mssv: m.mssv,
            full_name: m.full_name,
            is_active: m.is_active != 0,
            is_me: m.id == student.id,
        })
        .collect();

    Ok(ok_response(MyTeamDto {
        id,
        name,
        created_at: to_utc(created_at),
        members,
    }))
}
