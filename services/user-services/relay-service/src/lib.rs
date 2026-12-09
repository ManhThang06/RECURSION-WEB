use std::sync::Arc;

use axum::{
    extract::{
        ws::{Message, WebSocket},
        Path, State, WebSocketUpgrade,
    },
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use chrono::{DateTime, NaiveDateTime, Utc};
use futures_util::{SinkExt, StreamExt};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use tokio::sync::broadcast::error::RecvError;

use user_shared::{
    error::{AppError, AppResult},
    opt_to_utc,
    realtime::RelayEvent,
    response::ok_response,
    security::StudentUser,
    AppState,
};

pub fn api_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/rounds/{round_id}/relay/session", get(get_my_relay_session))
        .route(
            "/relay/sessions/{session_id}/steps/submit",
            post(submit_relay_step),
        )
}

pub fn ws_router() -> Router<Arc<AppState>> {
    Router::new().route("/relay/{session_id}", get(ws_relay_session))
}

#[derive(Deserialize)]
pub struct SubmitStepRequest {
    pub sent_message: String,
}

#[derive(Deserialize)]
struct WsClientPayload {
    event: String,
    sent_message: Option<String>,
}

#[derive(FromRow)]
struct SessionRow {
    id: u64,
    round_id: u64,
    team_id: u64,
    status: String,
    started_at: Option<NaiveDateTime>,
    ended_at: Option<NaiveDateTime>,
}

#[derive(FromRow)]
struct StepRow {
    id: u64,
    student_id: u64,
    student_full_name: String,
    step_order: u32,
    received_message: Option<String>,
    sent_message: Option<String>,
    received_at: Option<NaiveDateTime>,
    sent_at: Option<NaiveDateTime>,
}

#[derive(Serialize)]
pub struct RelayChainStepStatus {
    pub step_order: u32,
    pub student_id: u64,
    pub student_full_name: String,
    pub status: &'static str,
    pub received_at: Option<DateTime<Utc>>,
    pub sent_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
pub struct MyRelayStepDto {
    pub id: u64,
    pub step_order: u32,
    pub is_my_turn: bool,
    pub received_message: Option<String>,
    pub sent_message: Option<String>,
    pub received_at: Option<DateTime<Utc>>,
    pub sent_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
pub struct StudentRelaySessionDto {
    pub id: u64,
    pub round_id: u64,
    pub team_id: u64,
    pub status: String,
    pub started_at: Option<DateTime<Utc>>,
    pub ended_at: Option<DateTime<Utc>>,
    pub my_step: Option<MyRelayStepDto>,
    pub steps: Vec<RelayChainStepStatus>,
}

#[derive(Serialize)]
pub struct StepSubmitResultDto {
    pub session_id: u64,
    pub step_order: u32,
    pub sent_at: DateTime<Utc>,
    pub session_status: String,
    pub next_step_order: Option<u32>,
}

/// Tính độ tương đồng chuẩn hóa (0.00 - 100.00%) dựa trên khoảng cách Levenshtein theo ký tự UTF-8.
pub fn compute_similarity_percent(original: &str, candidate: &str) -> Decimal {
    let a: Vec<char> = original.trim().chars().collect();
    let b: Vec<char> = candidate.trim().chars().collect();

    if a.is_empty() && b.is_empty() {
        return Decimal::new(10000, 2);
    }
    let max_len = a.len().max(b.len());
    if max_len == 0 {
        return Decimal::new(10000, 2);
    }

    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut curr: Vec<usize> = vec![0; b.len() + 1];

    for (i, ca) in a.iter().enumerate() {
        curr[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            curr[j + 1] = (prev[j + 1] + 1)
                .min(curr[j] + 1)
                .min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }

    let dist = prev[b.len()];
    let ratio = 1.0 - (dist as f64 / max_len as f64);
    let pct_hundredths = (ratio.clamp(0.0, 1.0) * 10000.0).round() as i64;
    Decimal::new(pct_hundredths, 2)
}

async fn load_safe_session_view(
    pool: &sqlx::MySqlPool,
    session: SessionRow,
    student_id: u64,
) -> AppResult<StudentRelaySessionDto> {
    let step_rows: Vec<StepRow> = sqlx::query_as(
        "SELECT stp.id, stp.student_id, st.full_name AS student_full_name,
                stp.step_order, stp.received_message, stp.sent_message,
                stp.received_at, stp.sent_at
         FROM relay_steps stp
         INNER JOIN students st ON st.id = stp.student_id
         WHERE stp.session_id = ?
         ORDER BY stp.step_order ASC",
    )
    .bind(session.id)
    .fetch_all(pool)
    .await?;

    let mut my_step = None;
    let mut steps = Vec::with_capacity(step_rows.len());

    for s in step_rows {
        let step_status = if s.sent_at.is_some() {
            "completed"
        } else if s.received_at.is_some() && session.status == "running" {
            "active"
        } else {
            "pending"
        };

        if s.student_id == student_id {
            let is_my_turn =
                session.status == "running" && s.received_at.is_some() && s.sent_at.is_none();
            my_step = Some(MyRelayStepDto {
                id: s.id,
                step_order: s.step_order,
                is_my_turn,
                // Chỉ trả received_message cho đúng người này khi đã đến lượt
                received_message: if s.received_at.is_some() {
                    s.received_message
                } else {
                    None
                },
                sent_message: s.sent_message,
                received_at: opt_to_utc(s.received_at),
                sent_at: opt_to_utc(s.sent_at),
            });
        }

        steps.push(RelayChainStepStatus {
            step_order: s.step_order,
            student_id: s.student_id,
            student_full_name: s.student_full_name,
            status: step_status,
            received_at: opt_to_utc(s.received_at),
            sent_at: opt_to_utc(s.sent_at),
        });
    }

    Ok(StudentRelaySessionDto {
        id: session.id,
        round_id: session.round_id,
        team_id: session.team_id,
        status: session.status,
        started_at: opt_to_utc(session.started_at),
        ended_at: opt_to_utc(session.ended_at),
        my_step,
        steps,
    })
}

async fn perform_step_submit(
    state: &Arc<AppState>,
    student: &StudentUser,
    session_id: u64,
    raw_message: &str,
) -> AppResult<StepSubmitResultDto> {
    let sent_message = raw_message.trim();
    if sent_message.is_empty() {
        return Err(AppError::bad_request(
            "EMPTY_MESSAGE",
            "Thông điệp gửi đi không được để trống.",
        ));
    }

    let mut tx = state.pool.begin().await?;

    let session_row: Option<(u64, String, String, String)> = sqlx::query_as(
        "SELECT rs.team_id,
                CAST(rs.status AS CHAR) AS session_status,
                CAST(r.status AS CHAR) AS round_status,
                rm.content AS original_message
         FROM relay_sessions rs
         INNER JOIN rounds r ON r.id = rs.round_id
         INNER JOIN relay_messages rm ON rm.id = rs.message_id
         WHERE rs.id = ?
         FOR UPDATE",
    )
    .bind(session_id)
    .fetch_optional(&mut *tx)
    .await?;

    let Some((team_id, session_status, round_status, original_message)) = session_row else {
        return Err(AppError::not_found(
            "RELAY_SESSION_NOT_FOUND",
            "Không tìm thấy phiên truyền tin.",
        ));
    };

    if team_id != student.team_id {
        return Err(AppError::forbidden(
            "FORBIDDEN_SESSION",
            "Bạn không thuộc đội của phiên truyền tin này.",
        ));
    }
    if round_status != "running" {
        return Err(AppError::forbidden(
            "ROUND_NOT_RUNNING",
            "Vòng chung kết hiện không trong trạng thái đang diễn ra.",
        ));
    }
    if session_status != "running" {
        return Err(AppError::conflict(
            "SESSION_NOT_RUNNING",
            "Phiên truyền tin hiện không ở trạng thái đang chạy.",
        ));
    }

    let my_step: Option<(u64, u32, Option<NaiveDateTime>, Option<NaiveDateTime>)> =
        sqlx::query_as(
            "SELECT id, step_order, received_at, sent_at
             FROM relay_steps
             WHERE session_id = ? AND student_id = ?
             FOR UPDATE",
        )
        .bind(session_id)
        .bind(student.id)
        .fetch_optional(&mut *tx)
        .await?;

    let Some((step_id, step_order, received_at, sent_at)) = my_step else {
        return Err(AppError::forbidden(
            "NOT_IN_RELAY_CHAIN",
            "Bạn không có trong danh sách truyền tin của phiên này.",
        ));
    };

    if received_at.is_none() {
        return Err(AppError::conflict(
            "NOT_YOUR_TURN",
            "Chưa tới lượt truyền tin của bạn.",
        ));
    }
    if sent_at.is_some() {
        return Err(AppError::conflict(
            "STEP_ALREADY_SUBMITTED",
            "Bạn đã gửi thông điệp cho lượt của mình rồi.",
        ));
    }

    let now_utc = Utc::now();
    let now_naive = now_utc.naive_utc();
    let similarity = compute_similarity_percent(&original_message, sent_message);

    sqlx::query(
        "UPDATE relay_steps
         SET sent_message = ?, similarity_percent = ?, sent_at = ?
         WHERE id = ?",
    )
    .bind(sent_message)
    .bind(similarity)
    .bind(now_naive)
    .bind(step_id)
    .execute(&mut *tx)
    .await?;

    let next_step: Option<(u64, u64, u32)> = sqlx::query_as(
        "SELECT id, student_id, step_order
         FROM relay_steps
         WHERE session_id = ? AND step_order = ?
         FOR UPDATE",
    )
    .bind(session_id)
    .bind(step_order + 1)
    .fetch_optional(&mut *tx)
    .await?;

    let (final_status, next_step_order, next_target) =
        if let Some((next_id, next_student_id, next_order)) = next_step {
            sqlx::query(
                "UPDATE relay_steps
                 SET received_message = ?, received_at = ?
                 WHERE id = ?",
            )
            .bind(sent_message)
            .bind(now_naive)
            .bind(next_id)
            .execute(&mut *tx)
            .await?;

            (
                "running".to_string(),
                Some(next_order),
                Some((next_student_id, next_order)),
            )
        } else {
            sqlx::query(
                "UPDATE relay_sessions
                 SET status = 'finished', final_message = ?, similarity_percent = ?, ended_at = ?
                 WHERE id = ?",
            )
            .bind(sent_message)
            .bind(similarity)
            .bind(now_naive)
            .bind(session_id)
            .execute(&mut *tx)
            .await?;

            ("finished".to_string(), None, None)
        };

    tx.commit().await?;

    // Phát sự kiện realtime sau khi transaction đã commit thành công
    state.relay_hub.publish(
        session_id,
        RelayEvent::StepCompleted {
            session_id,
            step_order,
            student_id: student.id,
            next_step_order,
            completed_at: now_utc,
        },
    );

    if let Some((target_student_id, next_order)) = next_target {
        state.relay_hub.publish(
            session_id,
            RelayEvent::YourTurn {
                session_id,
                target_student_id,
                step_order: next_order,
                received_message: sent_message.to_string(),
                received_at: now_utc,
            },
        );
    } else {
        state.relay_hub.publish(
            session_id,
            RelayEvent::SessionFinished {
                session_id,
                ended_at: now_utc,
            },
        );
    }

    Ok(StepSubmitResultDto {
        session_id,
        step_order,
        sent_at: now_utc,
        session_status: final_status,
        next_step_order,
    })
}

pub async fn get_my_relay_session(
    State(state): State<Arc<AppState>>,
    student: StudentUser,
    Path(round_id): Path<u64>,
) -> AppResult<impl IntoResponse> {
    let round_check: Option<(String,)> = sqlx::query_as(
        "SELECT CAST(r.round_type AS CHAR)
         FROM team_rounds tr
         INNER JOIN rounds r ON r.id = tr.round_id
         WHERE tr.team_id = ? AND tr.round_id = ? AND r.status <> 'draft'",
    )
    .bind(student.team_id)
    .bind(round_id)
    .fetch_optional(&state.pool)
    .await?;

    match round_check {
        None => {
            return Err(AppError::forbidden(
                "TEAM_NOT_IN_ROUND",
                "Đội của bạn không tham gia vòng thi này.",
            ))
        }
        Some((rt,)) if rt != "relay" => {
            return Err(AppError::bad_request(
                "NOT_A_RELAY_ROUND",
                "Vòng thi này không phải vòng truyền tin.",
            ))
        }
        _ => {}
    }

    let session: Option<SessionRow> = sqlx::query_as(
        "SELECT id, round_id, team_id, CAST(status AS CHAR) AS status, started_at, ended_at
         FROM relay_sessions
         WHERE round_id = ? AND team_id = ?",
    )
    .bind(round_id)
    .bind(student.team_id)
    .fetch_optional(&state.pool)
    .await?;

    let Some(session) = session else {
        return Err(AppError::not_found(
            "RELAY_SESSION_NOT_FOUND",
            "BTC chưa khởi tạo phiên truyền tin cho đội của bạn.",
        ));
    };

    let dto = load_safe_session_view(&state.pool, session, student.id).await?;
    Ok(ok_response(dto))
}

pub async fn submit_relay_step(
    State(state): State<Arc<AppState>>,
    student: StudentUser,
    Path(session_id): Path<u64>,
    Json(payload): Json<SubmitStepRequest>,
) -> AppResult<impl IntoResponse> {
    let result = perform_step_submit(&state, &student, session_id, &payload.sent_message).await?;
    Ok(ok_response(result))
}

pub async fn ws_relay_session(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
    student: StudentUser,
    Path(session_id): Path<u64>,
) -> AppResult<impl IntoResponse> {
    let session: Option<SessionRow> = sqlx::query_as(
        "SELECT id, round_id, team_id, CAST(status AS CHAR) AS status, started_at, ended_at
         FROM relay_sessions
         WHERE id = ? AND team_id = ?",
    )
    .bind(session_id)
    .bind(student.team_id)
    .fetch_optional(&state.pool)
    .await?;

    let Some(session) = session else {
        return Err(AppError::forbidden(
            "FORBIDDEN_SESSION",
            "Bạn không có quyền truy cập phiên truyền tin này.",
        ));
    };

    Ok(ws.on_upgrade(move |socket| handle_relay_socket(socket, state, student, session)))
}

async fn handle_relay_socket(
    socket: WebSocket,
    state: Arc<AppState>,
    student: StudentUser,
    initial_session: SessionRow,
) {
    let session_id = initial_session.id;
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.relay_hub.subscribe(session_id);

    // Gửi trạng thái ban đầu (đã lọc theo student_id)
    if let Ok(view) = load_safe_session_view(&state.pool, initial_session, student.id).await {
        let state_msg = serde_json::json!({
            "event": "relay:state",
            "server_time": Utc::now(),
            "data": view,
        });
        if sender
            .send(Message::Text(state_msg.to_string().into()))
            .await
            .is_err()
        {
            return;
        }

        if let Some(ref my) = view.my_step {
            if my.is_my_turn {
                if let (Some(msg), Some(rec_at)) = (&my.received_message, my.received_at) {
                    let turn_msg = serde_json::json!({
                        "event": "relay:your_turn",
                        "session_id": session_id,
                        "step_order": my.step_order,
                        "received_message": msg,
                        "received_at": rec_at,
                    });
                    if sender
                        .send(Message::Text(turn_msg.to_string().into()))
                        .await
                        .is_err()
                    {
                        return;
                    }
                }
            }
        }
    }

    loop {
        tokio::select! {
            broadcast_res = rx.recv() => {
                match broadcast_res {
                    Ok(RelayEvent::YourTurn {
                        session_id,
                        target_student_id,
                        step_order,
                        received_message,
                        received_at,
                    }) => {
                        // Chỉ gửi thông điệp tới đúng sinh viên đến lượt
                        if target_student_id == student.id {
                            let payload = serde_json::json!({
                                "event": "relay:your_turn",
                                "session_id": session_id,
                                "step_order": step_order,
                                "received_message": received_message,
                                "received_at": received_at,
                            });
                            if sender.send(Message::Text(payload.to_string().into())).await.is_err() {
                                break;
                            }
                        }
                    }
                    Ok(other_event) => {
                        if let Ok(text) = serde_json::to_string(&other_event) {
                            if sender.send(Message::Text(text.into())).await.is_err() {
                                break;
                            }
                        }
                    }
                    Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => break,
                }
            }
            incoming = receiver.next() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {
                        match serde_json::from_str::<WsClientPayload>(&text) {
                            Ok(cmd) if cmd.event == "relay:step_submit" => {
                                let msg = cmd.sent_message.unwrap_or_default();
                                match perform_step_submit(&state, &student, session_id, &msg).await {
                                    Ok(res) => {
                                        let ack = serde_json::json!({
                                            "event": "relay:submit_ack",
                                            "data": res,
                                        });
                                        if sender.send(Message::Text(ack.to_string().into())).await.is_err() {
                                            break;
                                        }
                                    }
                                    Err(err) => {
                                        let err_msg = serde_json::json!({
                                            "event": "relay:error",
                                            "message": err.to_string(),
                                        });
                                        if sender.send(Message::Text(err_msg.to_string().into())).await.is_err() {
                                            break;
                                        }
                                    }
                                }
                            }
                            _ => {
                                let err_msg = serde_json::json!({
                                    "event": "relay:error",
                                    "message": "Sự kiện WebSocket không hợp lệ.",
                                });
                                let _ = sender.send(Message::Text(err_msg.to_string().into())).await;
                            }
                        }
                    }
                    Some(Ok(Message::Ping(payload))) => {
                        if sender.send(Message::Pong(payload)).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Err(err)) => {
                        tracing::debug!(error = %err, "Relay WS closed with error");
                        break;
                    }
                    _ => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn similarity_exact_and_partial_utf8() {
        assert_eq!(
            compute_similarity_percent("Đệ quy là hàm gọi lại chính nó", "Đệ quy là hàm gọi lại chính nó"),
            Decimal::new(10000, 2)
        );
        assert_eq!(
            compute_similarity_percent("abcd", "abce"),
            Decimal::new(7500, 2)
        );
        assert_eq!(
            compute_similarity_percent("abc", "xyz"),
            Decimal::new(0, 2)
        );
    }
}
