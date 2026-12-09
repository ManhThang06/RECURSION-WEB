use std::sync::Arc;

use axum::{
    extract::State,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use axum_extra::extract::CookieJar;
use chrono::{DateTime, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use user_shared::{
    error::{AppError, AppResult},
    opt_to_utc,
    response::ok_response,
    security::{
        build_auth_cookie, build_clear_cookie, create_student_jwt, verify_password, StudentUser,
    },
    to_utc, AppState,
};

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/auth/login", post(login))
        .route("/auth/logout", post(logout))
        .route("/auth/me", get(me))
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub mssv: String,
    pub password: String,
}

#[derive(FromRow)]
struct StudentAuthRow {
    id: u64,
    mssv: String,
    password_hash: String,
    full_name: String,
    team_id: u64,
    team_name: String,
    is_active: i8,
    last_login_at: Option<NaiveDateTime>,
    created_at: NaiveDateTime,
}

#[derive(Serialize)]
pub struct StudentProfile {
    pub id: u64,
    pub mssv: String,
    pub full_name: String,
    pub team_id: u64,
    pub team_name: String,
    pub role: &'static str,
    pub last_login_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl From<StudentAuthRow> for StudentProfile {
    fn from(r: StudentAuthRow) -> Self {
        Self {
            id: r.id,
            mssv: r.mssv,
            full_name: r.full_name,
            team_id: r.team_id,
            team_name: r.team_name,
            role: "student",
            last_login_at: opt_to_utc(r.last_login_at),
            created_at: to_utc(r.created_at),
        }
    }
}

pub async fn login(
    State(state): State<Arc<AppState>>,
    jar: CookieJar,
    Json(payload): Json<LoginRequest>,
) -> AppResult<impl IntoResponse> {
    let mssv = payload.mssv.trim();
    if mssv.is_empty() || payload.password.is_empty() {
        return Err(AppError::bad_request(
            "INVALID_INPUT",
            "MSSV và mật khẩu không được để trống.",
        ));
    }

    let row: Option<StudentAuthRow> = sqlx::query_as(
        "SELECT s.id, s.mssv, s.password_hash, s.full_name, s.team_id, t.name AS team_name,
                s.is_active, s.last_login_at, s.created_at
         FROM students s
         INNER JOIN teams t ON t.id = s.team_id
         WHERE s.mssv = ?",
    )
    .bind(mssv)
    .fetch_optional(&state.pool)
    .await?;

    let Some(mut student) = row else {
        return Err(AppError::unauthorized(
            "INVALID_CREDENTIALS",
            "MSSV hoặc mật khẩu không đúng.",
        ));
    };

    if student.is_active == 0 {
        return Err(AppError::forbidden(
            "STUDENT_DISABLED",
            "Tài khoản sinh viên đã bị khóa.",
        ));
    }

    if !verify_password(&payload.password, &student.password_hash) {
        return Err(AppError::unauthorized(
            "INVALID_CREDENTIALS",
            "MSSV hoặc mật khẩu không đúng.",
        ));
    }

    let now_naive = Utc::now().naive_utc();
    sqlx::query("UPDATE students SET last_login_at = ? WHERE id = ?")
        .bind(now_naive)
        .bind(student.id)
        .execute(&state.pool)
        .await?;
    student.last_login_at = Some(now_naive);

    let token = create_student_jwt(student.id, &student.mssv, student.team_id, &state.config)?;
    let cookie = build_auth_cookie(token, &state.config);
    let updated_jar = jar.add(cookie);

    Ok((updated_jar, ok_response(StudentProfile::from(student))))
}

pub async fn logout(
    State(state): State<Arc<AppState>>,
    _student: StudentUser,
    jar: CookieJar,
) -> AppResult<impl IntoResponse> {
    let cookie = build_clear_cookie(&state.config);
    let updated_jar = jar.remove(cookie);
    Ok((
        updated_jar,
        ok_response(serde_json::json!({ "logged_out": true })),
    ))
}

pub async fn me(
    State(state): State<Arc<AppState>>,
    student: StudentUser,
) -> AppResult<impl IntoResponse> {
    let row: StudentAuthRow = sqlx::query_as(
        "SELECT s.id, s.mssv, s.password_hash, s.full_name, s.team_id, t.name AS team_name,
                s.is_active, s.last_login_at, s.created_at
         FROM students s
         INNER JOIN teams t ON t.id = s.team_id
         WHERE s.id = ?",
    )
    .bind(student.id)
    .fetch_one(&state.pool)
    .await?;

    Ok(ok_response(StudentProfile::from(row)))
}
