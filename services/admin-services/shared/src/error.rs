use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Serialize)]
struct ErrorEnvelope {
    error: ErrorBody,
}

#[derive(Debug, Serialize)]
struct ErrorBody {
    code: String,
    message: String,
    details: Option<Value>,
}

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{message}")]
    Custom {
        status: StatusCode,
        code: &'static str,
        message: String,
        details: Option<Value>,
    },

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
}

impl AppError {
    pub fn bad_request(code: &'static str, message: impl Into<String>) -> Self {
        Self::Custom {
            status: StatusCode::BAD_REQUEST,
            code,
            message: message.into(),
            details: None,
        }
    }

    pub fn unauthorized(code: &'static str, message: impl Into<String>) -> Self {
        Self::Custom {
            status: StatusCode::UNAUTHORIZED,
            code,
            message: message.into(),
            details: None,
        }
    }

    pub fn forbidden(code: &'static str, message: impl Into<String>) -> Self {
        Self::Custom {
            status: StatusCode::FORBIDDEN,
            code,
            message: message.into(),
            details: None,
        }
    }

    pub fn not_found(code: &'static str, message: impl Into<String>) -> Self {
        Self::Custom {
            status: StatusCode::NOT_FOUND,
            code,
            message: message.into(),
            details: None,
        }
    }

    pub fn conflict(code: &'static str, message: impl Into<String>) -> Self {
        Self::Custom {
            status: StatusCode::CONFLICT,
            code,
            message: message.into(),
            details: None,
        }
    }

    pub fn payload_too_large(code: &'static str, message: impl Into<String>) -> Self {
        Self::Custom {
            status: StatusCode::PAYLOAD_TOO_LARGE,
            code,
            message: message.into(),
            details: None,
        }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::Custom {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            code: "INTERNAL_ERROR",
            message: message.into(),
            details: None,
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::Custom {
                status,
                code,
                message,
                details,
            } => (
                status,
                Json(ErrorEnvelope {
                    error: ErrorBody {
                        code: code.to_string(),
                        message,
                        details,
                    },
                }),
            )
                .into_response(),
            AppError::Database(err) => {
                if let sqlx::Error::Database(db_err) = &err {
                    let mysql_code = db_err.code().unwrap_or_default();
                    match mysql_code.as_ref() {
                        "23000" => {
                            let msg = db_err.message();
                            if msg.contains("Duplicate entry") {
                                return AppError::conflict(
                                    "DUPLICATE_ENTRY",
                                    "Dữ liệu đã tồn tại (trùng khóa duy nhất).",
                                )
                                .into_response();
                            }
                            if msg.contains("Cannot delete or update a parent row") {
                                return AppError::conflict(
                                    "RESOURCE_IN_USE",
                                    "Không thể xóa bản ghi vì đang được tham chiếu bởi dữ liệu khác.",
                                )
                                .into_response();
                            }
                            if msg.contains("Cannot add or update a child row") {
                                return AppError::bad_request(
                                    "INVALID_REFERENCE",
                                    "Tham chiếu dữ liệu không hợp lệ hoặc không tồn tại.",
                                )
                                .into_response();
                            }
                        }
                        "HY000" => {
                            if db_err.message().contains("Check constraint") {
                                return AppError::bad_request(
                                    "CONSTRAINT_VIOLATION",
                                    "Dữ liệu vi phạm ràng buộc kiểm tra của cơ sở dữ liệu.",
                                )
                                .into_response();
                            }
                        }
                        _ => {}
                    }
                }

                if matches!(err, sqlx::Error::RowNotFound) {
                    return AppError::not_found("NOT_FOUND", "Không tìm thấy tài nguyên.")
                        .into_response();
                }

                tracing::error!(error = %err, "Unhandled database error");
                AppError::internal("Đã xảy ra lỗi cơ sở dữ liệu.").into_response()
            }
        }
    }
}

pub type AppResult<T> = Result<T, AppError>;

