use std::collections::{HashMap, HashSet};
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
pub struct CreateRelayMessageRequest {
    pub title: Option<String>,
    pub content: String,
}

#[derive(Deserialize)]
pub struct UpdateRelayMessageRequest {
    pub title: Option<String>,
    pub content: Option<String>,
}

#[derive(Deserialize)]
pub struct CreateRelaySessionRequest {
    pub team_id: u64,
    pub message_id: u64,
    pub student_ids: Vec<u64>,
}

#[derive(Deserialize)]
pub struct UpdateRelayScoreRequest {
    pub score: Decimal,
    pub similarity_percent: Option<Decimal>,
    pub status: Option<String>,
}

#[derive(FromRow)]
struct RelayMessageRow {
    id: u64,
    round_id: u64,
    title: Option<String>,
    content: String,
    created_by: Option<u64>,
    created_at: NaiveDateTime,
}

#[derive(Serialize)]
pub struct RelayMessageDto {
    pub id: u64,
    pub round_id: u64,
    pub title: Option<String>,
    pub content: String,
    pub created_by: Option<u64>,
    pub created_at: DateTime<Utc>,
}

impl From<RelayMessageRow> for RelayMessageDto {
    fn from(r: RelayMessageRow) -> Self {
        Self {
            id: r.id,
            round_id: r.round_id,
            title: r.title,
            content: r.content,
            created_by: r.created_by,
            created_at: to_utc(r.created_at),
        }
    }
}

#[derive(FromRow)]
struct RelaySessionRow {
    id: u64,
    round_id: u64,
    team_id: u64,
    team_name: String,
    message_id: u64,
    original_message: String,
    status: String,
    final_message: Option<String>,
    similarity_percent: Option<Decimal>,
    score: Option<Decimal>,
    started_at: Option<NaiveDateTime>,
    ended_at: Option<NaiveDateTime>,
    created_at: NaiveDateTime,
    updated_at: NaiveDateTime,
}

#[derive(FromRow)]
struct RelayStepRow {
    id: u64,
    session_id: u64,
    student_id: u64,
    student_mssv: String,
    student_full_name: String,
    step_order: u32,
    received_message: Option<String>,
    sent_message: Option<String>,
    similarity_percent: Option<Decimal>,
    received_at: Option<NaiveDateTime>,
    sent_at: Option<NaiveDateTime>,
}

#[derive(Serialize)]
pub struct RelayStepDto {
    pub id: u64,
    pub student_id: u64,
    pub student_mssv: String,
    pub student_full_name: String,
    pub step_order: u32,
    pub received_message: Option<String>,
    pub sent_message: Option<String>,
    pub similarity_percent: Option<Decimal>,
    pub received_at: Option<DateTime<Utc>>,
    pub sent_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
pub struct RelaySessionDto {
    pub id: u64,
    pub round_id: u64,
    pub team_id: u64,
    pub team_name: String,
    pub message_id: u64,
    pub original_message: String,
    pub status: String,
    pub final_message: Option<String>,
    pub similarity_percent: Option<Decimal>,
    pub score: Option<Decimal>,
    pub started_at: Option<DateTime<Utc>>,
    pub ended_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub steps: Vec<RelayStepDto>,
}

async fn ensure_relay_round(pool: &sqlx::MySqlPool, round_id: u64) -> AppResult<()> {
    let row: Option<(String,)> =
        sqlx::query_as("SELECT CAST(round_type AS CHAR) FROM rounds WHERE id = ?")
            .bind(round_id)
            .fetch_optional(pool)
            .await?;

    match row {
        None => Err(AppError::not_found("ROUND_NOT_FOUND", "Không tìm thấy vòng thi.")),
        Some((rt,)) if rt != "relay" => Err(AppError::bad_request(
            "NOT_A_RELAY_ROUND",
            "Vòng thi này không phải loại 'relay' (truyền tin).",
        )),
        _ => Ok(()),
    }
}

async fn fetch_session_by_id(pool: &sqlx::MySqlPool, session_id: u64) -> AppResult<RelaySessionDto> {
    let s: Option<RelaySessionRow> = sqlx::query_as(
        "SELECT rs.id, rs.round_id, rs.team_id, t.name AS team_name,
                rs.message_id, rm.content AS original_message,
                CAST(rs.status AS CHAR) AS status,
                rs.final_message, rs.similarity_percent, rs.score,
                rs.started_at, rs.ended_at, rs.created_at, rs.updated_at
         FROM relay_sessions rs
         INNER JOIN teams t ON t.id = rs.team_id
         INNER JOIN relay_messages rm ON rm.id = rs.message_id
         WHERE rs.id = ?",
    )
    .bind(session_id)
    .fetch_optional(pool)
    .await?;

    let Some(s) = s else {
        return Err(AppError::not_found(
            "RELAY_SESSION_NOT_FOUND",
            "Không tìm thấy phiên truyền tin.",
        ));
    };

    let steps: Vec<RelayStepRow> = sqlx::query_as(
        "SELECT stp.id, stp.session_id, stp.student_id,
                st.mssv AS student_mssv, st.full_name AS student_full_name,
                stp.step_order, stp.received_message, stp.sent_message,
                stp.similarity_percent, stp.received_at, stp.sent_at
         FROM relay_steps stp
         INNER JOIN students st ON st.id = stp.student_id
         WHERE stp.session_id = ?
         ORDER BY stp.step_order ASC",
    )
    .bind(session_id)
    .fetch_all(pool)
    .await?;

    Ok(RelaySessionDto {
        id: s.id,
        round_id: s.round_id,
        team_id: s.team_id,
        team_name: s.team_name,
        message_id: s.message_id,
        original_message: s.original_message,
        status: s.status,
        final_message: s.final_message,
        similarity_percent: s.similarity_percent,
        score: s.score,
        started_at: opt_to_utc(s.started_at),
        ended_at: opt_to_utc(s.ended_at),
        created_at: to_utc(s.created_at),
        updated_at: to_utc(s.updated_at),
        steps: steps
            .into_iter()
            .map(|st| RelayStepDto {
                id: st.id,
                student_id: st.student_id,
                student_mssv: st.student_mssv,
                student_full_name: st.student_full_name,
                step_order: st.step_order,
                received_message: st.received_message,
                sent_message: st.sent_message,
                similarity_percent: st.similarity_percent,
                received_at: opt_to_utc(st.received_at),
                sent_at: opt_to_utc(st.sent_at),
            })
            .collect(),
    })
}

pub async fn list_relay_messages(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(round_id): Path<u64>,
) -> AppResult<impl IntoResponse> {
    ensure_relay_round(&state.pool, round_id).await?;

    let rows: Vec<RelayMessageRow> = sqlx::query_as(
        "SELECT id, round_id, title, content, created_by, created_at
         FROM relay_messages WHERE round_id = ? ORDER BY id ASC",
    )
    .bind(round_id)
    .fetch_all(&state.pool)
    .await?;

    let items: Vec<RelayMessageDto> = rows.into_iter().map(RelayMessageDto::from).collect();
    Ok(ok_response(items))
}

pub async fn create_relay_message(
    State(state): State<Arc<AppState>>,
    admin: AdminUser,
    Path(round_id): Path<u64>,
    Json(payload): Json<CreateRelayMessageRequest>,
) -> AppResult<impl IntoResponse> {
    ensure_relay_round(&state.pool, round_id).await?;

    let content = payload.content.trim();
    if content.is_empty() {
        return Err(AppError::bad_request(
            "EMPTY_MESSAGE",
            "Nội dung thông điệp gốc không được để trống.",
        ));
    }

    let title = payload.title.map(|t| t.trim().to_string()).filter(|t| !t.is_empty());
    if let Some(ref t) = title {
        if t.len() > 100 {
            return Err(AppError::bad_request(
                "INVALID_TITLE",
                "Tiêu đề thông điệp tối đa 100 ký tự.",
            ));
        }
    }

    let res = sqlx::query(
        "INSERT INTO relay_messages (round_id, title, content, created_by) VALUES (?, ?, ?, ?)",
    )
    .bind(round_id)
    .bind(title)
    .bind(content)
    .bind(admin.id)
    .execute(&state.pool)
    .await?;

    let row: RelayMessageRow = sqlx::query_as(
        "SELECT id, round_id, title, content, created_by, created_at
         FROM relay_messages WHERE id = ?",
    )
    .bind(res.last_insert_id())
    .fetch_one(&state.pool)
    .await?;

    Ok(created_response(RelayMessageDto::from(row)))
}

pub async fn update_relay_message(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(message_id): Path<u64>,
    Json(payload): Json<UpdateRelayMessageRequest>,
) -> AppResult<impl IntoResponse> {
    let existing: Option<RelayMessageRow> = sqlx::query_as(
        "SELECT id, round_id, title, content, created_by, created_at
         FROM relay_messages WHERE id = ?",
    )
    .bind(message_id)
    .fetch_optional(&state.pool)
    .await?;

    let Some(cur) = existing else {
        return Err(AppError::not_found(
            "RELAY_MESSAGE_NOT_FOUND",
            "Không tìm thấy thông điệp gốc.",
        ));
    };

    let new_title = match payload.title {
        Some(t) => {
            let trimmed = t.trim().to_string();
            if trimmed.len() > 100 {
                return Err(AppError::bad_request(
                    "INVALID_TITLE",
                    "Tiêu đề thông điệp tối đa 100 ký tự.",
                ));
            }
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            }
        }
        None => cur.title,
    };

    let new_content = match payload.content {
        Some(c) => {
            let trimmed = c.trim().to_string();
            if trimmed.is_empty() {
                return Err(AppError::bad_request(
                    "EMPTY_MESSAGE",
                    "Nội dung thông điệp gốc không được để trống.",
                ));
            }
            trimmed
        }
        None => cur.content,
    };

    sqlx::query("UPDATE relay_messages SET title = ?, content = ? WHERE id = ?")
        .bind(new_title)
        .bind(new_content)
        .bind(message_id)
        .execute(&state.pool)
        .await?;

    let updated: RelayMessageRow = sqlx::query_as(
        "SELECT id, round_id, title, content, created_by, created_at
         FROM relay_messages WHERE id = ?",
    )
    .bind(message_id)
    .fetch_one(&state.pool)
    .await?;

    Ok(ok_response(RelayMessageDto::from(updated)))
}

pub async fn delete_relay_message(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(message_id): Path<u64>,
) -> AppResult<impl IntoResponse> {
    let res = sqlx::query("DELETE FROM relay_messages WHERE id = ?")
        .bind(message_id)
        .execute(&state.pool)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found(
            "RELAY_MESSAGE_NOT_FOUND",
            "Không tìm thấy thông điệp gốc.",
        ));
    }

    Ok(ok_response(serde_json::json!({ "deleted_id": message_id })))
}

pub async fn list_relay_sessions(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(round_id): Path<u64>,
) -> AppResult<impl IntoResponse> {
    ensure_relay_round(&state.pool, round_id).await?;

    let sessions: Vec<RelaySessionRow> = sqlx::query_as(
        "SELECT rs.id, rs.round_id, rs.team_id, t.name AS team_name,
                rs.message_id, rm.content AS original_message,
                CAST(rs.status AS CHAR) AS status,
                rs.final_message, rs.similarity_percent, rs.score,
                rs.started_at, rs.ended_at, rs.created_at, rs.updated_at
         FROM relay_sessions rs
         INNER JOIN teams t ON t.id = rs.team_id
         INNER JOIN relay_messages rm ON rm.id = rs.message_id
         WHERE rs.round_id = ?
         ORDER BY rs.id ASC",
    )
    .bind(round_id)
    .fetch_all(&state.pool)
    .await?;

    let step_rows: Vec<RelayStepRow> = sqlx::query_as(
        "SELECT stp.id, stp.session_id, stp.student_id,
                st.mssv AS student_mssv, st.full_name AS student_full_name,
                stp.step_order, stp.received_message, stp.sent_message,
                stp.similarity_percent, stp.received_at, stp.sent_at
         FROM relay_steps stp
         INNER JOIN relay_sessions rs ON rs.id = stp.session_id
         INNER JOIN students st ON st.id = stp.student_id
         WHERE rs.round_id = ?
         ORDER BY stp.session_id ASC, stp.step_order ASC",
    )
    .bind(round_id)
    .fetch_all(&state.pool)
    .await?;

    let mut step_map: HashMap<u64, Vec<RelayStepDto>> = HashMap::new();
    for st in step_rows {
        step_map.entry(st.session_id).or_default().push(RelayStepDto {
            id: st.id,
            student_id: st.student_id,
            student_mssv: st.student_mssv,
            student_full_name: st.student_full_name,
            step_order: st.step_order,
            received_message: st.received_message,
            sent_message: st.sent_message,
            similarity_percent: st.similarity_percent,
            received_at: opt_to_utc(st.received_at),
            sent_at: opt_to_utc(st.sent_at),
        });
    }

    let items: Vec<RelaySessionDto> = sessions
        .into_iter()
        .map(|s| RelaySessionDto {
            id: s.id,
            round_id: s.round_id,
            team_id: s.team_id,
            team_name: s.team_name,
            message_id: s.message_id,
            original_message: s.original_message,
            status: s.status,
            final_message: s.final_message,
            similarity_percent: s.similarity_percent,
            score: s.score,
            started_at: opt_to_utc(s.started_at),
            ended_at: opt_to_utc(s.ended_at),
            created_at: to_utc(s.created_at),
            updated_at: to_utc(s.updated_at),
            steps: step_map.remove(&s.id).unwrap_or_default(),
        })
        .collect();

    Ok(ok_response(items))
}

pub async fn create_relay_session(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(round_id): Path<u64>,
    Json(payload): Json<CreateRelaySessionRequest>,
) -> AppResult<impl IntoResponse> {
    ensure_relay_round(&state.pool, round_id).await?;

    if payload.student_ids.is_empty() {
        return Err(AppError::bad_request(
            "EMPTY_STUDENT_CHAIN",
            "Danh sách thứ tự sinh viên truyền tin không được rỗng.",
        ));
    }
    let unique_students: HashSet<u64> = payload.student_ids.iter().copied().collect();
    if unique_students.len() != payload.student_ids.len() {
        return Err(AppError::bad_request(
            "DUPLICATE_STUDENT_IN_CHAIN",
            "Mỗi sinh viên chỉ được xuất hiện một lần trong phiên truyền tin.",
        ));
    }

    let msg_round: Option<(u64,)> =
        sqlx::query_as("SELECT round_id FROM relay_messages WHERE id = ?")
            .bind(payload.message_id)
            .fetch_optional(&state.pool)
            .await?;

    match msg_round {
        None => {
            return Err(AppError::not_found(
                "RELAY_MESSAGE_NOT_FOUND",
                "Không tìm thấy thông điệp gốc.",
            ))
        }
        Some((mr,)) if mr != round_id => {
            return Err(AppError::bad_request(
                "MESSAGE_ROUND_MISMATCH",
                "Thông điệp gốc không thuộc vòng thi này.",
            ))
        }
        _ => {}
    }

    let mut tx = state.pool.begin().await?;
    let res = sqlx::query(
        "INSERT INTO relay_sessions (round_id, team_id, message_id, status)
         VALUES (?, ?, ?, 'waiting')",
    )
    .bind(round_id)
    .bind(payload.team_id)
    .bind(payload.message_id)
    .execute(&mut *tx)
    .await?;

    let session_id = res.last_insert_id();

    for (idx, student_id) in payload.student_ids.iter().enumerate() {
        let step_order = (idx + 1) as u32;
        sqlx::query(
            "INSERT INTO relay_steps (session_id, team_id, student_id, step_order)
             VALUES (?, ?, ?, ?)",
        )
        .bind(session_id)
        .bind(payload.team_id)
        .bind(student_id)
        .bind(step_order)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    let created = fetch_session_by_id(&state.pool, session_id).await?;
    Ok(created_response(created))
}

pub async fn start_relay_session(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(session_id): Path<u64>,
) -> AppResult<impl IntoResponse> {
    let row: Option<(String, String)> = sqlx::query_as(
        "SELECT CAST(rs.status AS CHAR), rm.content
         FROM relay_sessions rs
         INNER JOIN relay_messages rm ON rm.id = rs.message_id
         WHERE rs.id = ?",
    )
    .bind(session_id)
    .fetch_optional(&state.pool)
    .await?;

    let Some((status, original_message)) = row else {
        return Err(AppError::not_found(
            "RELAY_SESSION_NOT_FOUND",
            "Không tìm thấy phiên truyền tin.",
        ));
    };

    if status != "waiting" {
        return Err(AppError::conflict(
            "INVALID_SESSION_STATE",
            format!("Chỉ có thể bắt đầu phiên đang ở trạng thái 'waiting' (hiện tại: '{status}')."),
        ));
    }

    let now = Utc::now().naive_utc();
    let mut tx = state.pool.begin().await?;

    sqlx::query("UPDATE relay_sessions SET status = 'running', started_at = ? WHERE id = ?")
        .bind(now)
        .bind(session_id)
        .execute(&mut *tx)
        .await?;

    sqlx::query(
        "UPDATE relay_steps
         SET received_message = ?, received_at = ?
         WHERE session_id = ? AND step_order = 1",
    )
    .bind(original_message)
    .bind(now)
    .bind(session_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    let updated = fetch_session_by_id(&state.pool, session_id).await?;
    Ok(ok_response(updated))
}

pub async fn abort_relay_session(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(session_id): Path<u64>,
) -> AppResult<impl IntoResponse> {
    let existing: Option<(String,)> =
        sqlx::query_as("SELECT CAST(status AS CHAR) FROM relay_sessions WHERE id = ?")
            .bind(session_id)
            .fetch_optional(&state.pool)
            .await?;

    let Some((status,)) = existing else {
        return Err(AppError::not_found(
            "RELAY_SESSION_NOT_FOUND",
            "Không tìm thấy phiên truyền tin.",
        ));
    };

    if status == "finished" || status == "aborted" {
        return Err(AppError::conflict(
            "INVALID_SESSION_STATE",
            format!("Phiên truyền tin đã ở trạng thái '{status}'."),
        ));
    }

    let now = Utc::now().naive_utc();
    sqlx::query("UPDATE relay_sessions SET status = 'aborted', ended_at = ? WHERE id = ?")
        .bind(now)
        .bind(session_id)
        .execute(&state.pool)
        .await?;

    let updated = fetch_session_by_id(&state.pool, session_id).await?;
    Ok(ok_response(updated))
}

pub async fn update_relay_session_score(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(session_id): Path<u64>,
    Json(payload): Json<UpdateRelayScoreRequest>,
) -> AppResult<impl IntoResponse> {
    if payload.score < Decimal::ZERO {
        return Err(AppError::bad_request(
            "INVALID_SCORE",
            "Điểm phiên truyền tin không được âm.",
        ));
    }
    if let Some(sim) = payload.similarity_percent {
        if sim < Decimal::ZERO || sim > Decimal::new(10000, 2) {
            return Err(AppError::bad_request(
                "INVALID_SIMILARITY",
                "similarity_percent phải nằm trong khoảng 0 đến 100.",
            ));
        }
    }
    if let Some(ref st) = payload.status {
        if !matches!(st.as_str(), "waiting" | "running" | "finished" | "aborted") {
            return Err(AppError::bad_request(
                "INVALID_SESSION_STATUS",
                "status chỉ nhận 'waiting', 'running', 'finished' hoặc 'aborted'.",
            ));
        }
    }

    let res = sqlx::query(
        "UPDATE relay_sessions
         SET score = ?,
             similarity_percent = COALESCE(?, similarity_percent),
             status = COALESCE(?, status)
         WHERE id = ?",
    )
    .bind(payload.score)
    .bind(payload.similarity_percent)
    .bind(payload.status)
    .bind(session_id)
    .execute(&state.pool)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found(
            "RELAY_SESSION_NOT_FOUND",
            "Không tìm thấy phiên truyền tin.",
        ));
    }

    let updated = fetch_session_by_id(&state.pool, session_id).await?;
    Ok(ok_response(updated))
}

