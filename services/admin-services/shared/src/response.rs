use axum::{http::StatusCode, response::IntoResponse, Json};
use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ApiMeta {
    pub server_time: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub data: T,
    pub meta: ApiMeta,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(data: T) -> (StatusCode, Json<Self>) {
        (
            StatusCode::OK,
            Json(Self {
                data,
                meta: ApiMeta {
                    server_time: Utc::now(),
                },
            }),
        )
    }

    pub fn created(data: T) -> (StatusCode, Json<Self>) {
        (
            StatusCode::CREATED,
            Json(Self {
                data,
                meta: ApiMeta {
                    server_time: Utc::now(),
                },
            }),
        )
    }
}

pub fn ok_response<T: Serialize>(data: T) -> impl IntoResponse {
    ApiResponse::ok(data)
}

pub fn created_response<T: Serialize>(data: T) -> impl IntoResponse {
    ApiResponse::created(data)
}

