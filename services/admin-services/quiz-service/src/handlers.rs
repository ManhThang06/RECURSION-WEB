use std::collections::HashMap;
use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    response::IntoResponse,
    Json,
};
use chrono::{DateTime, NaiveDateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, QueryBuilder};

use admin_shared::{
    error::{AppError, AppResult},
    opt_to_utc, to_utc,
    response::{created_response, ok_response},
    security::AdminUser,
    AppState,
};

#[derive(Deserialize)]
pub struct QuestionOptionInput {
    pub label: String,
    pub content: String,
    pub is_correct: bool,
}

#[derive(Deserialize)]
pub struct CreateQuestionRequest {
    pub question_type: String,
    pub content: String,
    pub points: Option<Decimal>,
    pub question_order: u32,
    pub reference_answer: Option<String>,
    pub options: Option<Vec<QuestionOptionInput>>,
}

#[derive(Deserialize)]
pub struct UpdateQuestionRequest {
    pub question_type: Option<String>,
    pub content: Option<String>,
    pub points: Option<Decimal>,
    pub question_order: Option<u32>,
    pub reference_answer: Option<String>,
    pub options: Option<Vec<QuestionOptionInput>>,
}

#[derive(Deserialize)]
pub struct ListSubmissionsQuery {
    pub team_id: Option<u64>,
    pub question_id: Option<u64>,
    pub question_type: Option<String>,
    pub ungraded: Option<bool>,
}

#[derive(Deserialize)]
pub struct GradeSubmissionRequest {
    pub score: Decimal,
    pub feedback: Option<String>,
    pub is_correct: Option<bool>,
}

#[derive(FromRow)]
struct QuestionRow {
    id: u64,
    round_id: u64,
    question_type: String,
    content: String,
    points: Decimal,
    question_order: u32,
    reference_answer: Option<String>,
    created_by: Option<u64>,
    created_at: NaiveDateTime,
    updated_at: NaiveDateTime,
}

#[derive(FromRow)]
struct OptionRow {
    id: u64,
    question_id: u64,
    label: String,
    content: String,
    is_correct: i8,
}

#[derive(Serialize)]
pub struct QuestionOptionDto {
    pub id: u64,
    pub label: String,
    pub content: String,
    pub is_correct: bool,
}

#[derive(Serialize)]
pub struct QuestionDto {
    pub id: u64,
    pub round_id: u64,
    pub question_type: String,
    pub content: String,
    pub points: Decimal,
    pub question_order: u32,
    pub reference_answer: Option<String>,
    pub created_by: Option<u64>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub options: Vec<QuestionOptionDto>,
}

#[derive(FromRow)]
struct SubmissionRow {
    id: u64,
    round_id: u64,
    question_id: u64,
    question_type: String,
    question_points: Decimal,
    team_id: u64,
    team_name: String,
    student_id: u64,
    student_mssv: String,
    student_full_name: String,
    selected_option_id: Option<u64>,
    answer_text: Option<String>,
    language: Option<String>,
    is_correct: Option<i8>,
    score: Option<Decimal>,
    graded_by: Option<u64>,
    graded_at: Option<NaiveDateTime>,
    feedback: Option<String>,
    submitted_at: NaiveDateTime,
    updated_at: NaiveDateTime,
}

#[derive(Serialize)]
pub struct SubmissionDto {
    pub id: u64,
    pub round_id: u64,
    pub question_id: u64,
    pub question_type: String,
    pub question_points: Decimal,
    pub team_id: u64,
    pub team_name: String,
    pub student_id: u64,
    pub student_mssv: String,
    pub student_full_name: String,
    pub selected_option_id: Option<u64>,
    pub answer_text: Option<String>,
    pub language: Option<String>,
    pub is_correct: Option<bool>,
    pub score: Option<Decimal>,
    pub graded_by: Option<u64>,
    pub graded_at: Option<DateTime<Utc>>,
    pub feedback: Option<String>,
    pub submitted_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<SubmissionRow> for SubmissionDto {
    fn from(r: SubmissionRow) -> Self {
        Self {
            id: r.id,
            round_id: r.round_id,
            question_id: r.question_id,
            question_type: r.question_type,
            question_points: r.question_points,
            team_id: r.team_id,
            team_name: r.team_name,
            student_id: r.student_id,
            student_mssv: r.student_mssv,
            student_full_name: r.student_full_name,
            selected_option_id: r.selected_option_id,
            answer_text: r.answer_text,
            language: r.language,
            is_correct: r.is_correct.map(|v| v != 0),
            score: r.score,
            graded_by: r.graded_by,
            graded_at: opt_to_utc(r.graded_at),
            feedback: r.feedback,
            submitted_at: to_utc(r.submitted_at),
            updated_at: to_utc(r.updated_at),
        }
    }
}

fn validate_question_type(qt: &str) -> Result<(), AppError> {
    match qt {
        "multiple_choice" | "essay_code" => Ok(()),
        _ => Err(AppError::bad_request(
            "INVALID_QUESTION_TYPE",
            "question_type chỉ nhận 'multiple_choice' hoặc 'essay_code'.",
        )),
    }
}

fn validate_options(options: &[QuestionOptionInput]) -> Result<(), AppError> {
    if options.len() < 2 {
        return Err(AppError::bad_request(
            "INVALID_OPTIONS",
            "Câu hỏi trắc nghiệm phải có ít nhất 2 lựa chọn.",
        ));
    }
    let correct_count = options.iter().filter(|o| o.is_correct).count();
    if correct_count != 1 {
        return Err(AppError::bad_request(
            "INVALID_CORRECT_OPTION",
            "Câu hỏi trắc nghiệm phải có đúng 1 đáp án đúng.",
        ));
    }
    for opt in options {
        let label = opt.label.trim();
        if label.chars().count() != 1 {
            return Err(AppError::bad_request(
                "INVALID_OPTION_LABEL",
                "Nhãn đáp án (label) phải gồm đúng 1 ký tự (ví dụ: A, B, C, D).",
            ));
        }
        if opt.content.trim().is_empty() {
            return Err(AppError::bad_request(
                "EMPTY_OPTION_CONTENT",
                "Nội dung đáp án không được để trống.",
            ));
        }
    }
    Ok(())
}

async fn fetch_question_by_id(pool: &sqlx::MySqlPool, question_id: u64) -> AppResult<QuestionDto> {
    let q: Option<QuestionRow> = sqlx::query_as(
        "SELECT id, round_id, CAST(question_type AS CHAR) AS question_type, content, points,
                question_order, reference_answer, created_by, created_at, updated_at
         FROM questions WHERE id = ?",
    )
    .bind(question_id)
    .fetch_optional(pool)
    .await?;

    let Some(q) = q else {
        return Err(AppError::not_found(
            "QUESTION_NOT_FOUND",
            "Không tìm thấy câu hỏi.",
        ));
    };

    let opts: Vec<OptionRow> = sqlx::query_as(
        "SELECT id, question_id, label, content, is_correct
         FROM question_options WHERE question_id = ? ORDER BY label ASC",
    )
    .bind(question_id)
    .fetch_all(pool)
    .await?;

    Ok(QuestionDto {
        id: q.id,
        round_id: q.round_id,
        question_type: q.question_type,
        content: q.content,
        points: q.points,
        question_order: q.question_order,
        reference_answer: q.reference_answer,
        created_by: q.created_by,
        created_at: to_utc(q.created_at),
        updated_at: to_utc(q.updated_at),
        options: opts
            .into_iter()
            .map(|o| QuestionOptionDto {
                id: o.id,
                label: o.label,
                content: o.content,
                is_correct: o.is_correct != 0,
            })
            .collect(),
    })
}

pub async fn list_questions(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(round_id): Path<u64>,
) -> AppResult<impl IntoResponse> {
    let round_exists: Option<(u64,)> = sqlx::query_as("SELECT id FROM rounds WHERE id = ?")
        .bind(round_id)
        .fetch_optional(&state.pool)
        .await?;
    if round_exists.is_none() {
        return Err(AppError::not_found("ROUND_NOT_FOUND", "Không tìm thấy vòng thi."));
    }

    let q_rows: Vec<QuestionRow> = sqlx::query_as(
        "SELECT id, round_id, CAST(question_type AS CHAR) AS question_type, content, points,
                question_order, reference_answer, created_by, created_at, updated_at
         FROM questions WHERE round_id = ? ORDER BY question_order ASC, id ASC",
    )
    .bind(round_id)
    .fetch_all(&state.pool)
    .await?;

    let opt_rows: Vec<OptionRow> = sqlx::query_as(
        "SELECT qo.id, qo.question_id, qo.label, qo.content, qo.is_correct
         FROM question_options qo
         INNER JOIN questions q ON q.id = qo.question_id
         WHERE q.round_id = ?
         ORDER BY qo.question_id ASC, qo.label ASC",
    )
    .bind(round_id)
    .fetch_all(&state.pool)
    .await?;

    let mut opt_map: HashMap<u64, Vec<QuestionOptionDto>> = HashMap::new();
    for o in opt_rows {
        opt_map.entry(o.question_id).or_default().push(QuestionOptionDto {
            id: o.id,
            label: o.label,
            content: o.content,
            is_correct: o.is_correct != 0,
        });
    }

    let questions: Vec<QuestionDto> = q_rows
        .into_iter()
        .map(|q| QuestionDto {
            id: q.id,
            round_id: q.round_id,
            question_type: q.question_type,
            content: q.content,
            points: q.points,
            question_order: q.question_order,
            reference_answer: q.reference_answer,
            created_by: q.created_by,
            created_at: to_utc(q.created_at),
            updated_at: to_utc(q.updated_at),
            options: opt_map.remove(&q.id).unwrap_or_default(),
        })
        .collect();

    Ok(ok_response(questions))
}

pub async fn create_question(
    State(state): State<Arc<AppState>>,
    admin: AdminUser,
    Path(round_id): Path<u64>,
    Json(payload): Json<CreateQuestionRequest>,
) -> AppResult<impl IntoResponse> {
    let round_type: Option<(String,)> =
        sqlx::query_as("SELECT CAST(round_type AS CHAR) FROM rounds WHERE id = ?")
            .bind(round_id)
            .fetch_optional(&state.pool)
            .await?;

    match round_type {
        None => return Err(AppError::not_found("ROUND_NOT_FOUND", "Không tìm thấy vòng thi.")),
        Some((rt,)) if rt != "quiz" => {
            return Err(AppError::bad_request(
                "NOT_A_QUIZ_ROUND",
                "Chỉ có thể thêm câu hỏi vào vòng thi loại 'quiz'.",
            ));
        }
        _ => {}
    }

    validate_question_type(&payload.question_type)?;
    if payload.content.trim().is_empty() {
        return Err(AppError::bad_request(
            "EMPTY_CONTENT",
            "Nội dung câu hỏi không được để trống.",
        ));
    }

    let points = payload.points.unwrap_or_else(|| Decimal::new(100, 2));
    if points < Decimal::ZERO {
        return Err(AppError::bad_request(
            "INVALID_POINTS",
            "Điểm câu hỏi không được âm.",
        ));
    }

    if payload.question_type == "multiple_choice" {
        let opts = payload.options.as_deref().unwrap_or(&[]);
        validate_options(opts)?;
    }

    let mut tx = state.pool.begin().await?;
    let res = sqlx::query(
        "INSERT INTO questions (round_id, question_type, content, points, question_order, reference_answer, created_by)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(round_id)
    .bind(&payload.question_type)
    .bind(payload.content.trim())
    .bind(points)
    .bind(payload.question_order)
    .bind(payload.reference_answer)
    .bind(admin.id)
    .execute(&mut *tx)
    .await?;

    let question_id = res.last_insert_id();

    if payload.question_type == "multiple_choice" {
        if let Some(opts) = payload.options {
            for opt in opts {
                sqlx::query(
                    "INSERT INTO question_options (question_id, label, content, is_correct)
                     VALUES (?, ?, ?, ?)",
                )
                .bind(question_id)
                .bind(opt.label.trim().to_uppercase())
                .bind(opt.content.trim())
                .bind(if opt.is_correct { 1i8 } else { 0i8 })
                .execute(&mut *tx)
                .await?;
            }
        }
    }

    tx.commit().await?;

    let created = fetch_question_by_id(&state.pool, question_id).await?;
    Ok(created_response(created))
}

pub async fn update_question(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(question_id): Path<u64>,
    Json(payload): Json<UpdateQuestionRequest>,
) -> AppResult<impl IntoResponse> {
    let current = fetch_question_by_id(&state.pool, question_id).await?;

    let question_type = match payload.question_type {
        Some(qt) => {
            validate_question_type(&qt)?;
            qt
        }
        None => current.question_type,
    };

    let content = match payload.content {
        Some(c) => {
            let trimmed = c.trim().to_string();
            if trimmed.is_empty() {
                return Err(AppError::bad_request(
                    "EMPTY_CONTENT",
                    "Nội dung câu hỏi không được để trống.",
                ));
            }
            trimmed
        }
        None => current.content,
    };

    let points = payload.points.unwrap_or(current.points);
    if points < Decimal::ZERO {
        return Err(AppError::bad_request(
            "INVALID_POINTS",
            "Điểm câu hỏi không được âm.",
        ));
    }

    let question_order = payload.question_order.unwrap_or(current.question_order);
    let reference_answer = payload.reference_answer.or(current.reference_answer);

    if let Some(opts) = payload.options.as_deref() {
        if question_type == "multiple_choice" {
            validate_options(opts)?;
        }
    }

    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "UPDATE questions
         SET question_type = ?, content = ?, points = ?, question_order = ?, reference_answer = ?
         WHERE id = ?",
    )
    .bind(&question_type)
    .bind(content)
    .bind(points)
    .bind(question_order)
    .bind(reference_answer)
    .bind(question_id)
    .execute(&mut *tx)
    .await?;

    if question_type == "essay_code" {
        sqlx::query("DELETE FROM question_options WHERE question_id = ?")
            .bind(question_id)
            .execute(&mut *tx)
            .await?;
    } else if let Some(opts) = payload.options {
        sqlx::query("DELETE FROM question_options WHERE question_id = ?")
            .bind(question_id)
            .execute(&mut *tx)
            .await?;

        for opt in opts {
            sqlx::query(
                "INSERT INTO question_options (question_id, label, content, is_correct)
                 VALUES (?, ?, ?, ?)",
            )
            .bind(question_id)
            .bind(opt.label.trim().to_uppercase())
            .bind(opt.content.trim())
            .bind(if opt.is_correct { 1i8 } else { 0i8 })
            .execute(&mut *tx)
            .await?;
        }
    }

    tx.commit().await?;

    let updated = fetch_question_by_id(&state.pool, question_id).await?;
    Ok(ok_response(updated))
}

pub async fn delete_question(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(question_id): Path<u64>,
) -> AppResult<impl IntoResponse> {
    let res = sqlx::query("DELETE FROM questions WHERE id = ?")
        .bind(question_id)
        .execute(&state.pool)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found(
            "QUESTION_NOT_FOUND",
            "Không tìm thấy câu hỏi.",
        ));
    }

    Ok(ok_response(serde_json::json!({ "deleted_id": question_id })))
}

pub async fn list_submissions(
    State(state): State<Arc<AppState>>,
    _admin: AdminUser,
    Path(round_id): Path<u64>,
    Query(query): Query<ListSubmissionsQuery>,
) -> AppResult<impl IntoResponse> {
    let round_exists: Option<(u64,)> = sqlx::query_as("SELECT id FROM rounds WHERE id = ?")
        .bind(round_id)
        .fetch_optional(&state.pool)
        .await?;
    if round_exists.is_none() {
        return Err(AppError::not_found("ROUND_NOT_FOUND", "Không tìm thấy vòng thi."));
    }

    let mut qb = QueryBuilder::new(
        "SELECT sub.id, sub.round_id, sub.question_id,
                CAST(q.question_type AS CHAR) AS question_type,
                q.points AS question_points,
                sub.team_id, t.name AS team_name,
                sub.student_id, st.mssv AS student_mssv, st.full_name AS student_full_name,
                sub.selected_option_id, sub.answer_text, sub.language,
                sub.is_correct, sub.score, sub.graded_by, sub.graded_at, sub.feedback,
                sub.submitted_at, sub.updated_at
         FROM submissions sub
         INNER JOIN questions q ON q.id = sub.question_id
         INNER JOIN teams t ON t.id = sub.team_id
         INNER JOIN students st ON st.id = sub.student_id
         WHERE sub.round_id = ",
    );
    qb.push_bind(round_id);

    if let Some(team_id) = query.team_id {
        qb.push(" AND sub.team_id = ").push_bind(team_id);
    }
    if let Some(question_id) = query.question_id {
        qb.push(" AND sub.question_id = ").push_bind(question_id);
    }
    if let Some(qt) = query.question_type.as_deref() {
        validate_question_type(qt)?;
        qb.push(" AND q.question_type = ").push_bind(qt);
    }
    if query.ungraded == Some(true) {
        qb.push(" AND sub.score IS NULL");
    }

    qb.push(" ORDER BY sub.question_id ASC, sub.team_id ASC");

    let rows: Vec<SubmissionRow> = qb.build_query_as().fetch_all(&state.pool).await?;
    let items: Vec<SubmissionDto> = rows.into_iter().map(SubmissionDto::from).collect();

    Ok(ok_response(items))
}

pub async fn grade_submission(
    State(state): State<Arc<AppState>>,
    admin: AdminUser,
    Path(submission_id): Path<u64>,
    Json(payload): Json<GradeSubmissionRequest>,
) -> AppResult<impl IntoResponse> {
    let meta: Option<(Decimal,)> = sqlx::query_as(
        "SELECT q.points
         FROM submissions sub
         INNER JOIN questions q ON q.id = sub.question_id
         WHERE sub.id = ?",
    )
    .bind(submission_id)
    .fetch_optional(&state.pool)
    .await?;

    let Some((max_points,)) = meta else {
        return Err(AppError::not_found(
            "SUBMISSION_NOT_FOUND",
            "Không tìm thấy bài nộp.",
        ));
    };

    if payload.score < Decimal::ZERO || payload.score > max_points {
        return Err(AppError::bad_request(
            "INVALID_SCORE",
            format!("Điểm chấm phải nằm trong khoảng 0 đến {max_points}."),
        ));
    }

    let is_correct_i8 = payload.is_correct.map(|b| if b { 1i8 } else { 0i8 });
    let graded_at = Utc::now().naive_utc();

    sqlx::query(
        "UPDATE submissions
         SET score = ?, feedback = ?, is_correct = COALESCE(?, is_correct),
             graded_by = ?, graded_at = ?
         WHERE id = ?",
    )
    .bind(payload.score)
    .bind(payload.feedback)
    .bind(is_correct_i8)
    .bind(admin.id)
    .bind(graded_at)
    .bind(submission_id)
    .execute(&state.pool)
    .await?;

    let row: SubmissionRow = sqlx::query_as(
        "SELECT sub.id, sub.round_id, sub.question_id,
                CAST(q.question_type AS CHAR) AS question_type,
                q.points AS question_points,
                sub.team_id, t.name AS team_name,
                sub.student_id, st.mssv AS student_mssv, st.full_name AS student_full_name,
                sub.selected_option_id, sub.answer_text, sub.language,
                sub.is_correct, sub.score, sub.graded_by, sub.graded_at, sub.feedback,
                sub.submitted_at, sub.updated_at
         FROM submissions sub
         INNER JOIN questions q ON q.id = sub.question_id
         INNER JOIN teams t ON t.id = sub.team_id
         INNER JOIN students st ON st.id = sub.student_id
         WHERE sub.id = ?",
    )
    .bind(submission_id)
    .fetch_one(&state.pool)
    .await?;

    Ok(ok_response(SubmissionDto::from(row)))
}

