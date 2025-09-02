use crate::ServiceState;
use crate::utils::responses::{ApiError, Error};
use axum::RequestPartsExt;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum_extra::TypedHeader;
use axum_extra::headers::Authorization;
use axum_extra::headers::authorization::Bearer;
use jsonwebtoken::Validation;
use jsonwebtoken::errors::ErrorKind;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Token {
    pub sub: String,
    pub exp: u64,
}

impl FromRequestParts<Arc<ServiceState>> for Token {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        _state: &Arc<ServiceState>,
    ) -> Result<Self, Self::Rejection> {
        // extracting token from header
        let TypedHeader(Authorization(bearer)) = parts
            .extract::<TypedHeader<Authorization<Bearer>>>()
            .await
            .map_err(|_| ApiError::unauthorized(Error::InvalidJWTTokenError()))?;

        // validate
        let token_data = jsonwebtoken::decode::<Token>(
            bearer.token(),
            &jsonwebtoken::DecodingKey::from_secret(_state.jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|e| {
            return if *e.kind() == ErrorKind::InvalidSignature {
                ApiError::unauthorized(Error::InvalidJWTTokenError())
            } else {
                ApiError::unauthorized(Error::JWTTokenExpiredError())
            };
        })?;

        Ok(token_data.claims)
    }
}

pub struct OptionalToken {
    pub claim: Option<Token>,
    pub access_token: Option<String>,
}

impl FromRequestParts<Arc<ServiceState>> for OptionalToken {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        _state: &Arc<ServiceState>,
    ) -> Result<Self, Self::Rejection> {
        let auth_header =
            TypedHeader::<Authorization<Bearer>>::from_request_parts(parts, _state).await;

        if auth_header.is_err() {
            return Ok(OptionalToken {
                claim: None,
                access_token: None,
            });
        }

        let bearer: TypedHeader<Authorization<Bearer>> = auth_header.unwrap();
        let token_data = jsonwebtoken::decode::<Token>(
            &bearer.token(),
            &jsonwebtoken::DecodingKey::from_secret(_state.jwt_secret.as_bytes()),
            &Validation::default(),
        );

        match token_data {
            Ok(token_data) => Ok(OptionalToken {
                claim: Some(token_data.claims),
                access_token: Some(bearer.token().to_string()),
            }),
            Err(_) => Ok(OptionalToken {
                claim: None,
                access_token: None,
            }),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct AuthInfo {
    pub username: String,
    pub password: String,
    pub email: String,
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct AuthInfoResponse {
    #[allow(dead_code)]
    code: u16,
    #[allow(dead_code)]
    status: String,
    pub data: AuthInfo,
}

#[derive(Debug, Serialize)]
pub struct TokenResponse {
    pub sub: String,
    pub access_token: String,
    pub refresh_token: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ValidationResponse {
    pub valid: bool,
    pub claims: Token,
}

#[derive(Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
    pub username: String,
}

#[derive(Serialize)]
pub struct RefreshResponse {
    pub username: String,
    pub refresh_token: String,
    pub access_token: String,
}