use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Serialize)]
pub struct ApiDataSuccess<T> {
    pub status: String,
    pub code: u16,
    pub data: T,
}

impl<T> ApiDataSuccess<T>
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

impl<T> IntoResponse for ApiDataSuccess<T>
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

#[derive(Serialize)]
pub struct ApiMessageSuccess {
    pub status: String,
    pub code: u16,
    pub message: String,
}

impl ApiMessageSuccess {
    pub fn create(message: String) -> Self {
        Self {
            status: String::from("success"),
            code: StatusCode::OK.as_u16(),
            message,
        }
    }
}

impl IntoResponse for ApiMessageSuccess {
    fn into_response(self) -> Response {
        (
            StatusCode::from_u16(self.code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
            [(axum::http::header::CONTENT_TYPE, "application/json")],
            Json(self),
        )
            .into_response()
    }
}

#[derive(Error, Debug)]
pub enum Error {
    #[error("Internal Network error: {0}")]
    InternalNetworkError(String),

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("JWT token signature verification failed")]
    InvalidJWTTokenError(),

    #[error("JWT token has expired.")]
    JWTTokenExpiredError(),

    #[error("Could not create JWT token.")]
    JWTCreationError(),

    #[error("Request token is invalid.")]
    InvalidRequestTokenError(),

    #[error("Could not parse value into the dedicated struct: {0}")]
    JsonParsingError(String),
}

#[derive(Serialize, Deserialize)]
pub struct ApiError {
    pub status: String,
    pub code: u16,
    pub error: String,
}

impl ApiError {
    #[allow(dead_code)]
    pub fn new(code: u16, error: Error) -> Self {
        Self {
            status: String::from("error"),
            code,
            error: error.to_string(),
        }
    }

    #[allow(dead_code)]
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

    #[allow(dead_code)]
    pub fn not_found(error: Error) -> Self {
        Self {
            status: "error".to_string(),
            code: StatusCode::NOT_FOUND.as_u16(),
            error: error.to_string(),
        }
    }

    pub fn unauthorized(error: Error) -> Self {
        Self {
            status: "error".to_string(),
            code: StatusCode::UNAUTHORIZED.as_u16(),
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
