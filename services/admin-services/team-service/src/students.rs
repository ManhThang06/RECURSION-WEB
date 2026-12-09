use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    response::IntoResponse,
    Json,
};
use chrono::{DateTime, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, QueryBuilder};

use admin_shared::{
    error::{AppError, AppResult},
    opt_to_utc, to_utc,
    response::{created_response, ok_response},
    security::{hash_password, AdminUser},
    AppState,
};

#[derive(Deserialize)]
pub struct ListStudentsQuery {
    pub team_id: Option<u64>,
    pub mssv: Option<String>,
    pub q: Option<String>,
}

#[derive(Deserialize)]
pub struct CreateStudentRequest {
    pub mssv: String,
    pub full_name: String,
    pub team_id: u64,
    pub password: String,
    pub is_active: Option<bool>,
}

#[derive(Deserialize)]
pub struct BulkCreateStudentsRequest {
    pub students: Vec<CreateStudentRequest>,
}

#[derive(Deserialize)]
pub struct UpdateStudentRequest {
    pub full_name: Option<String>,
    pub team_id: Option<u64>,
    pub is_active: Option<bool>,
    pub password: Option<String>,
}

#[derive(FromRow)]
struct StudentRow {
    id: u64,
    mssv: String,
    full_name: String,
    team_id: u64,
    team_name: String,
    is_active: i8,
    last_login_at: Option<NaiveDateTime>,
    created_by: Option<u64>,
    created_at: NaiveDateTime,
    updated_at: NaiveDateTime,
}

#[derive(Serialize)]
pub struct StudentDto {
    pub id: u64,
    pub mssv: String,
    pub full_name: String,
    pub team_id: u64,
    pub team_name: String,
    pub is_active: bool,
    pub last_login_at: Option<DateTime<Utc>>,
    pub created_by: Option<u64>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<StudentRow> for StudentDto {
    fn from(r: StudentRow) -> Self {
        Self {
            id: r.id,
            mssv: r.mssv,
            full_name: r.full_name,
            team_id: r.team_id,
            team_name: r.team_name,
            is_active: r.is_active != 0,
            last_login_at: opt_to_utc(r.last_login_at),
            created_by: r.created_by,
            created_at: to_utc(r.created_at),
            updated_at: to_utc(r.updated_at),
        }
    }
}

async fn fetch_student_by_id(pool: &sqlx::MySqlPool, student_id: u64) -> AppResult<StudentDto> {
    let row: Option<StudentRow> = sqlx::query_as(
        "SELECT s.id, s.mssv, s.full_name, s.team_id, t.name AS team_name, s.is_active,
                s.last_login_at, s.created_by, s.created_at, s.updated_at
         FROM students s
         INNER JOIN teams t ON t.id = s.team_id
         WHERE s.id = ?",
    )
    .bind(student_id)
    .fetch_optional(pool)
    .await?;

    row.map(StudentDto::from)
        .ok_or_else(|| AppError::not_found("STUDENT_NOT_FOUND", "Không tìm thấy sinh viên."))
}

pub async fn list_students(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Query(query): Query<ListStudentsQuery>,
) -> AppResult<impl IntoResponse> {
    let mut qb = QueryBuilder::new(
        "SELECT s.id, s.mssv, s.full_name, s.team_id, t.name AS team_name, s.is_active,
                s.last_login_at, s.created_by, s.created_at, s.updated_at
         FROM students s
         INNER JOIN teams t ON t.id = s.team_id
         WHERE 1=1",
    );

    if let Some(team_id) = query.team_id {
        qb.push(" AND s.team_id = ").push_bind(team_id);
    }
    if let Some(mssv) = query.mssv.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND s.mssv = ").push_bind(mssv);
    }
    if let Some(q) = query.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let pattern = format!("%{q}%");
        qb.push(" AND (s.mssv LIKE ")
            .push_bind(pattern.clone())
            .push(" OR s.full_name LIKE ")
            .push_bind(pattern)
            .push(")");
    }

    qb.push(" ORDER BY s.id ASC");

    let rows: Vec<StudentRow> = qb.build_query_as().fetch_all(&state.pool).await?;
    let students: Vec<StudentDto> = rows.into_iter().map(StudentDto::from).collect();

    Ok(ok_response(students))
}

pub async fn create_student(
    State(state): State<Arc<AppState>>,
    admin: AdminUser,
    Json(payload): Json<CreateStudentRequest>,
) -> AppResult<impl IntoResponse> {
    let mssv = payload.mssv.trim();
    let full_name = payload.full_name.trim();
    if mssv.is_empty() || mssv.len() > 20 {
        return Err(AppError::bad_request(
            "INVALID_MSSV",
            "MSSV phải từ 1 đến 20 ký tự.",
        ));
    }
    if full_name.is_empty() || full_name.len() > 100 {
        return Err(AppError::bad_request(
            "INVALID_FULL_NAME",
            "Họ tên phải từ 1 đến 100 ký tự.",
        ));
    }

    let password_hash = hash_password(&payload.password)?;
    let is_active: i8 = if payload.is_active.unwrap_or(true) { 1 } else { 0 };

    let res = sqlx::query(
        "INSERT INTO students (mssv, password_hash, full_name, team_id, is_active, created_by)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(mssv)
    .bind(password_hash)
    .bind(full_name)
    .bind(payload.team_id)
    .bind(is_active)
    .bind(admin.id)
    .execute(&state.pool)
    .await?;

    let student = fetch_student_by_id(&state.pool, res.last_insert_id()).await?;
    Ok(created_response(student))
}

pub async fn bulk_create_students(
    State(state): State<Arc<AppState>>,
    admin: AdminUser,
    Json(payload): Json<BulkCreateStudentsRequest>,
) -> AppResult<impl IntoResponse> {
    if payload.students.is_empty() {
        return Err(AppError::bad_request(
            "EMPTY_LIST",
            "Danh sách sinh viên không được rỗng.",
        ));
    }
    if payload.students.len() > 200 {
        return Err(AppError::bad_request(
            "BATCH_TOO_LARGE",
            "Mỗi lần nhập hàng loạt tối đa 200 sinh viên.",
        ));
    }

    let mut prepared = Vec::with_capacity(payload.students.len());
    for item in payload.students {
        let mssv = item.mssv.trim().to_string();
        let full_name = item.full_name.trim().to_string();
        if mssv.is_empty() || mssv.len() > 20 {
            return Err(AppError::bad_request(
                "INVALID_MSSV",
                format!("MSSV không hợp lệ: '{mssv}'."),
            ));
        }
        if full_name.is_empty() || full_name.len() > 100 {
            return Err(AppError::bad_request(
                "INVALID_FULL_NAME",
                format!("Họ tên không hợp lệ cho MSSV '{mssv}'."),
            ));
        }
        let hash = hash_password(&item.password)?;
        let active: i8 = if item.is_active.unwrap_or(true) { 1 } else { 0 };
        prepared.push((mssv, hash, full_name, item.team_id, active));
    }

    let mut tx = state.pool.begin().await?;
    let mut created_ids = Vec::with_capacity(prepared.len());

    for (mssv, hash, full_name, team_id, active) in prepared {
        let res = sqlx::query(
            "INSERT INTO students (mssv, password_hash, full_name, team_id, is_active, created_by)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(mssv)
        .bind(hash)
        .bind(full_name)
        .bind(team_id)
        .bind(active)
        .bind(admin.id)
        .execute(&mut *tx)
        .await?;
        created_ids.push(res.last_insert_id());
    }

    tx.commit().await?;

    Ok(created_response(serde_json::json!({
        "created_count": created_ids.len(),
        "student_ids": created_ids,
    })))
}

pub async fn update_student(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(student_id): Path<u64>,
    Json(payload): Json<UpdateStudentRequest>,
) -> AppResult<impl IntoResponse> {
    let existing: Option<(String, u64, i8)> =
        sqlx::query_as("SELECT full_name, team_id, is_active FROM students WHERE id = ?")
            .bind(student_id)
            .fetch_optional(&state.pool)
            .await?;

    let Some((cur_name, cur_team_id, cur_active)) = existing else {
        return Err(AppError::not_found(
            "STUDENT_NOT_FOUND",
            "Không tìm thấy sinh viên.",
        ));
    };

    let new_name = match payload.full_name {
        Some(n) => {
            let trimmed = n.trim().to_string();
            if trimmed.is_empty() || trimmed.len() > 100 {
                return Err(AppError::bad_request(
                    "INVALID_FULL_NAME",
                    "Họ tên phải từ 1 đến 100 ký tự.",
                ));
            }
            trimmed
        }
        None => cur_name,
    };

    let new_team_id = payload.team_id.unwrap_or(cur_team_id);
    let new_active = match payload.is_active {
        Some(true) => 1i8,
        Some(false) => 0i8,
        None => cur_active,
    };

    if let Some(plain_pw) = payload.password {
        let hash = hash_password(&plain_pw)?;
        sqlx::query(
            "UPDATE students SET full_name = ?, team_id = ?, is_active = ?, password_hash = ? WHERE id = ?",
        )
        .bind(new_name)
        .bind(new_team_id)
        .bind(new_active)
        .bind(hash)
        .bind(student_id)
        .execute(&state.pool)
        .await?;
    } else {
        sqlx::query("UPDATE students SET full_name = ?, team_id = ?, is_active = ? WHERE id = ?")
            .bind(new_name)
            .bind(new_team_id)
            .bind(new_active)
            .bind(student_id)
            .execute(&state.pool)
            .await?;
    }

    let student = fetch_student_by_id(&state.pool, student_id).await?;
    Ok(ok_response(student))
}

pub async fn delete_student(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(student_id): Path<u64>,
) -> AppResult<impl IntoResponse> {
    let res = sqlx::query("DELETE FROM students WHERE id = ?")
        .bind(student_id)
        .execute(&state.pool)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found(
            "STUDENT_NOT_FOUND",
            "Không tìm thấy sinh viên.",
        ));
    }

    Ok(ok_response(serde_json::json!({ "deleted_id": student_id })))
}

