use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use thiserror::Error;

#[derive(Serialize)]
pub struct ApiSuccess<T> {
    pub status: String,
    pub code: u16,
    pub data: T,
}

impl<T> ApiSuccess<T>
where
    T: Serialize,
{
    pub fn create(data: T) -> Self {
        Self {
            status: String::from("success"),
            code: StatusCode::OK.as_u16(),
            data,
        }
    }
}

impl<T> IntoResponse for ApiSuccess<T>
where
    T: Serialize,
{
    fn into_response(self) -> Response {
        (
            StatusCode::OK,
            [(axum::http::header::CONTENT_TYPE, "application/json")],
            Json(self),
        )
            .into_response()
    }
}

#[derive(Error, Debug)]
pub enum Error {
    #[error("Database error: {0}")]
    DbError(#[from] sqlx::Error),

    #[error("Invalidation error: {0}")]
    InvalidationError(String),

    #[error("Could not find {0} with the id {1}")]
    NotFound(String, String),
}

#[derive(Serialize)]
pub struct ApiError {
    pub status: String,
    pub code: u16,
    pub error: String,
}

impl ApiError {
    pub fn new(code: u16, error: Error) -> Self {
        Self {
            status: String::from("error"),
            code,
            error: error.to_string(),
        }
    }

    pub fn bad_request(error: Error) -> Self {
        Self {
            status: "error".to_string(),
            code: StatusCode::BAD_REQUEST.as_u16(),
            error: error.to_string(),
        }
    }

    pub fn internal_server_error(error: Error) -> Self {
        Self {
            status: "error".to_string(),
            code: StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
            error: error.to_string(),
        }
    }

    pub fn not_found(error: Error) -> Self {
        Self {
            status: "error".to_string(),
            code: StatusCode::NOT_FOUND.as_u16(),
            error: error.to_string(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            StatusCode::from_u16(self.code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
            [(axum::http::header::CONTENT_TYPE, "application/json")],
            Json(self),
        )
            .into_response()
    }
}
