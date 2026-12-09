use std::collections::HashMap;
use std::sync::Arc;

use axum::{
    extract::{Path, State},
    response::IntoResponse,
    routing::{get, put},
    Json, Router,
};
use chrono::{DateTime, NaiveDateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use user_shared::{
    error::{AppError, AppResult},
    response::ok_response,
    security::StudentUser,
    to_utc, AppState,
};

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/rounds/{round_id}/questions", get(list_exam_questions))
        .route("/rounds/{round_id}/submissions", get(list_team_submissions))
        .route(
            "/rounds/{round_id}/questions/{question_id}/submission",
            put(upsert_submission),
        )
}

#[derive(FromRow)]
struct RoundGuardRow {
    round_type: String,
    status: String,
    start_time: Option<NaiveDateTime>,
    end_time: Option<NaiveDateTime>,
}

#[derive(FromRow)]
struct ExamQuestionRow {
    id: u64,
    round_id: u64,
    question_type: String,
    content: String,
    points: Decimal,
    question_order: u32,
}

#[derive(FromRow)]
struct ExamOptionRow {
    id: u64,
    question_id: u64,
    label: String,
    content: String,
}

/// DTO câu hỏi trả về cho sinh viên: tuyệt đối không chứa `reference_answer` và `is_correct`.
#[derive(Serialize)]
pub struct ExamOptionDto {
    pub id: u64,
    pub label: String,
    pub content: String,
}

#[derive(Serialize)]
pub struct ExamQuestionDto {
    pub id: u64,
    pub round_id: u64,
    pub question_type: String,
    pub content: String,
    pub points: Decimal,
    pub question_order: u32,
    pub options: Vec<ExamOptionDto>,
}

#[derive(Deserialize)]
pub struct SubmitAnswerRequest {
    pub selected_option_id: Option<u64>,
    pub answer_text: Option<String>,
    pub language: Option<String>,
}

#[derive(FromRow)]
struct TeamSubmissionRow {
    id: u64,
    round_id: u64,
    question_id: u64,
    team_id: u64,
    student_id: u64,
    selected_option_id: Option<u64>,
    answer_text: Option<String>,
    language: Option<String>,
    score: Option<Decimal>,
    feedback: Option<String>,
    submitted_at: NaiveDateTime,
    updated_at: NaiveDateTime,
}

#[derive(Serialize)]
pub struct TeamSubmissionDto {
    pub id: u64,
    pub round_id: u64,
    pub question_id: u64,
    pub team_id: u64,
    pub student_id: u64,
    pub selected_option_id: Option<u64>,
    pub answer_text: Option<String>,
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedback: Option<String>,
    pub submitted_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

async fn verify_team_in_quiz_round(
    pool: &sqlx::MySqlPool,
    team_id: u64,
    round_id: u64,
    require_running: bool,
) -> AppResult<String> {
    let row: Option<RoundGuardRow> = sqlx::query_as(
        "SELECT CAST(r.round_type AS CHAR) AS round_type,
                CAST(r.status AS CHAR) AS status,
                r.start_time, r.end_time
         FROM team_rounds tr
         INNER JOIN rounds r ON r.id = tr.round_id
         WHERE tr.team_id = ? AND tr.round_id = ?",
    )
    .bind(team_id)
    .bind(round_id)
    .fetch_optional(pool)
    .await?;

    let Some(guard) = row else {
        return Err(AppError::forbidden(
            "TEAM_NOT_IN_ROUND",
            "Đội của bạn không có trong danh sách tham gia vòng thi này.",
        ));
    };

    if guard.round_type != "quiz" {
        return Err(AppError::bad_request(
            "NOT_A_QUIZ_ROUND",
            "Vòng thi này không phải vòng trắc nghiệm/tự luận.",
        ));
    }

    if require_running {
        if guard.status != "running" {
            return Err(AppError::forbidden(
                "ROUND_NOT_RUNNING",
                "Vòng thi hiện chưa mở hoặc đã kết thúc.",
            ));
        }
        let now = Utc::now().naive_utc();
        if let Some(st) = guard.start_time {
            if now < st {
                return Err(AppError::forbidden(
                    "ROUND_NOT_STARTED",
                    "Chưa đến thời gian bắt đầu làm bài.",
                ));
            }
        }
        if let Some(et) = guard.end_time {
            if now > et {
                return Err(AppError::forbidden(
                    "ROUND_TIME_EXPIRED",
                    "Đã hết thời gian làm bài của vòng thi này.",
                ));
            }
        }
    } else if guard.status != "running" && guard.status != "finished" {
        return Err(AppError::forbidden(
            "ROUND_NOT_OPEN",
            "Vòng thi chưa bắt đầu.",
        ));
    }

    Ok(guard.status)
}

pub async fn list_exam_questions(
    State(state): State<Arc<AppState>>,
    student: StudentUser,
    Path(round_id): Path<u64>,
) -> AppResult<impl IntoResponse> {
    verify_team_in_quiz_round(&state.pool, student.team_id, round_id, true).await?;

    let q_rows: Vec<ExamQuestionRow> = sqlx::query_as(
        "SELECT id, round_id, CAST(question_type AS CHAR) AS question_type,
                content, points, question_order
         FROM questions
         WHERE round_id = ?
         ORDER BY question_order ASC, id ASC",
    )
    .bind(round_id)
    .fetch_all(&state.pool)
    .await?;

    let opt_rows: Vec<ExamOptionRow> = sqlx::query_as(
        "SELECT qo.id, qo.question_id, qo.label, qo.content
         FROM question_options qo
         INNER JOIN questions q ON q.id = qo.question_id
         WHERE q.round_id = ?
         ORDER BY qo.question_id ASC, qo.label ASC",
    )
    .bind(round_id)
    .fetch_all(&state.pool)
    .await?;

    let mut opt_map: HashMap<u64, Vec<ExamOptionDto>> = HashMap::new();
    for o in opt_rows {
        opt_map.entry(o.question_id).or_default().push(ExamOptionDto {
            id: o.id,
            label: o.label,
            content: o.content,
        });
    }

    let items: Vec<ExamQuestionDto> = q_rows
        .into_iter()
        .map(|q| ExamQuestionDto {
            id: q.id,
            round_id: q.round_id,
            question_type: q.question_type,
            content: q.content,
            points: q.points,
            question_order: q.question_order,
            options: opt_map.remove(&q.id).unwrap_or_default(),
        })
        .collect();

    Ok(ok_response(items))
}

pub async fn list_team_submissions(
    State(state): State<Arc<AppState>>,
    student: StudentUser,
    Path(round_id): Path<u64>,
) -> AppResult<impl IntoResponse> {
    let status = verify_team_in_quiz_round(&state.pool, student.team_id, round_id, false).await?;
    let reveal_grades = status == "finished";

    let rows: Vec<TeamSubmissionRow> = sqlx::query_as(
        "SELECT id, round_id, question_id, team_id, student_id,
                selected_option_id, answer_text, language,
                score, feedback, submitted_at, updated_at
         FROM submissions
         WHERE round_id = ? AND team_id = ?
         ORDER BY question_id ASC",
    )
    .bind(round_id)
    .bind(student.team_id)
    .fetch_all(&state.pool)
    .await?;

    let items: Vec<TeamSubmissionDto> = rows
        .into_iter()
        .map(|r| TeamSubmissionDto {
            id: r.id,
            round_id: r.round_id,
            question_id: r.question_id,
            team_id: r.team_id,
            student_id: r.student_id,
            selected_option_id: r.selected_option_id,
            answer_text: r.answer_text,
            language: r.language,
            score: if reveal_grades { r.score } else { None },
            feedback: if reveal_grades { r.feedback } else { None },
            submitted_at: to_utc(r.submitted_at),
            updated_at: to_utc(r.updated_at),
        })
        .collect();

    Ok(ok_response(items))
}

pub async fn upsert_submission(
    State(state): State<Arc<AppState>>,
    student: StudentUser,
    Path((round_id, question_id)): Path<(u64, u64)>,
    Json(payload): Json<SubmitAnswerRequest>,
) -> AppResult<impl IntoResponse> {
    verify_team_in_quiz_round(&state.pool, student.team_id, round_id, true).await?;

    let q: Option<(String, Decimal)> = sqlx::query_as(
        "SELECT CAST(question_type AS CHAR), points
         FROM questions
         WHERE id = ? AND round_id = ?",
    )
    .bind(question_id)
    .bind(round_id)
    .fetch_optional(&state.pool)
    .await?;

    let Some((question_type, points)) = q else {
        return Err(AppError::not_found(
            "QUESTION_NOT_FOUND",
            "Câu hỏi không tồn tại trong vòng thi này.",
        ));
    };

    let now = Utc::now().naive_utc();

    if question_type == "multiple_choice" {
        let Some(selected_option_id) = payload.selected_option_id else {
            return Err(AppError::bad_request(
                "MISSING_OPTION",
                "Câu trắc nghiệm yêu cầu selected_option_id.",
            ));
        };

        let opt: Option<(i8,)> = sqlx::query_as(
            "SELECT is_correct FROM question_options WHERE id = ? AND question_id = ?",
        )
        .bind(selected_option_id)
        .bind(question_id)
        .fetch_optional(&state.pool)
        .await?;

        let Some((is_correct,)) = opt else {
            return Err(AppError::bad_request(
                "INVALID_OPTION",
                "Đáp án được chọn không thuộc câu hỏi này.",
            ));
        };

        let score = if is_correct != 0 {
            points
        } else {
            Decimal::ZERO
        };

        sqlx::query(
            "INSERT INTO submissions
                (round_id, question_id, team_id, student_id, selected_option_id,
                 answer_text, language, is_correct, score, graded_by, graded_at, submitted_at)
             VALUES (?, ?, ?, ?, ?, NULL, NULL, ?, ?, NULL, NULL, ?)
             ON DUPLICATE KEY UPDATE
                student_id = VALUES(student_id),
                selected_option_id = VALUES(selected_option_id),
                answer_text = NULL,
                language = NULL,
                is_correct = VALUES(is_correct),
                score = VALUES(score),
                graded_by = NULL,
                graded_at = NULL,
                submitted_at = VALUES(submitted_at)",
        )
        .bind(round_id)
        .bind(question_id)
        .bind(student.team_id)
        .bind(student.id)
        .bind(selected_option_id)
        .bind(is_correct)
        .bind(score)
        .bind(now)
        .execute(&state.pool)
        .await?;
    } else {
        let answer_text = payload
            .answer_text
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                AppError::bad_request(
                    "EMPTY_ANSWER",
                    "Bài tự luận code tay yêu cầu nội dung answer_text không rỗng.",
                )
            })?;

        let language = payload
            .language
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());

        if let Some(lang) = language {
            if lang.len() > 30 {
                return Err(AppError::bad_request(
                    "INVALID_LANGUAGE",
                    "Tên ngôn ngữ lập trình tối đa 30 ký tự.",
                ));
            }
        }

        sqlx::query(
            "INSERT INTO submissions
                (round_id, question_id, team_id, student_id, selected_option_id,
                 answer_text, language, is_correct, score, graded_by, graded_at, submitted_at)
             VALUES (?, ?, ?, ?, NULL, ?, ?, NULL, NULL, NULL, NULL, ?)
             ON DUPLICATE KEY UPDATE
                student_id = VALUES(student_id),
                selected_option_id = NULL,
                answer_text = VALUES(answer_text),
                language = VALUES(language),
                is_correct = NULL,
                score = NULL,
                graded_by = NULL,
                graded_at = NULL,
                submitted_at = VALUES(submitted_at)",
        )
        .bind(round_id)
        .bind(question_id)
        .bind(student.team_id)
        .bind(student.id)
        .bind(answer_text)
        .bind(language)
        .bind(now)
        .execute(&state.pool)
        .await?;
    }

    let saved: TeamSubmissionRow = sqlx::query_as(
        "SELECT id, round_id, question_id, team_id, student_id,
                selected_option_id, answer_text, language,
                score, feedback, submitted_at, updated_at
         FROM submissions
         WHERE team_id = ? AND question_id = ?",
    )
    .bind(student.team_id)
    .bind(question_id)
    .fetch_one(&state.pool)
    .await?;

    // Không bao giờ trả về điểm hay đáp án đúng trong lúc vòng đang mở
    Ok(ok_response(TeamSubmissionDto {
        id: saved.id,
        round_id: saved.round_id,
        question_id: saved.question_id,
        team_id: saved.team_id,
        student_id: saved.student_id,
        selected_option_id: saved.selected_option_id,
        answer_text: saved.answer_text,
        language: saved.language,
        score: None,
        feedback: None,
        submitted_at: to_utc(saved.submitted_at),
        updated_at: to_utc(saved.updated_at),
    }))
}
