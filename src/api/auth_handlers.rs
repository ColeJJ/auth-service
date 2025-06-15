use crate::ServiceState;
use crate::models::auth::{
    AuthInfoResponse, LoginRequest, OptionalToken, RefreshRequest, RefreshResponse, Token,
    TokenResponse, ValidationResponse,
};
use crate::services::auth_service::validate_pw;
use crate::utils::responses::{ApiDataSuccess, ApiError, ApiMessageSuccess, Error};
use crate::utils::security::{generate_access_token, generate_refresh_token};
use axum::Json;
use axum::extract::State;
use axum_macros::debug_handler;
use redis::Commands;
use std::sync::Arc;

#[debug_handler]
pub async fn login(
    State(_state): State<Arc<ServiceState>>,
    _optional_token: OptionalToken,
    Json(body): Json<LoginRequest>,
) -> Result<ApiDataSuccess<TokenResponse>, ApiError> {
    if _optional_token.claim.is_some() {
        return Ok(ApiDataSuccess::create(TokenResponse {
            sub: _optional_token.claim.unwrap().sub,
            access_token: _optional_token.access_token.unwrap(),
            refresh_token: None,
        }));
    }

    let req = _state
        .http_client
        .get(format!(
            "{}/api/v1/getAuthInfo?username={}",
            std::env::var("USER_SERVICE_URL")
                .unwrap_or_else(|_| "http://localhost:8000".to_string()),
            body.username
        ))
        .send()
        .await
        .map_err(|e| ApiError::internal_server_error(Error::InternalNetworkError(e.to_string())))?;

    if !req.status().is_success() {
        let api_error = req.json::<ApiError>().await.unwrap_or_else(|e| {
            ApiError::internal_server_error(Error::InternalNetworkError(e.to_string()))
        });

        return Err(api_error);
    }

    let auth_info_resp = req
        .json::<AuthInfoResponse>()
        .await
        .map_err(|e| ApiError::internal_server_error(Error::JsonParsingError(e.to_string())))?;

    if !validate_pw(&body.password, &auth_info_resp.data.password) {
        return Err(ApiError::unauthorized(Error::ValidationError(
            "The given password does not match.".to_string(),
        )));
    }

    let access_token = generate_access_token(&auth_info_resp.data.username, &_state.jwt_secret)
        .map_err(|e| ApiError::internal_server_error(e))?;
    let refresh_token = generate_refresh_token();

    let mut con = _state
        .redis_client
        .get_connection()
        .expect("Could not connect to redis.");
    con.set_ex::<&String, String, ()>(&refresh_token, body.username, 60 * 15)
        .expect("Could not set refresh token in redis store.");

    Ok(ApiDataSuccess::create(TokenResponse {
        sub: auth_info_resp.data.username,
        access_token,
        refresh_token: Some(refresh_token),
    }))
}

pub async fn validate(
    State(_state): State<Arc<ServiceState>>,
    claims: Token,
) -> Result<ApiDataSuccess<ValidationResponse>, ApiError> {
    Ok(ApiDataSuccess::create(ValidationResponse {
        valid: true,
        claims,
    }))
}

pub async fn refresh(
    State(_state): State<Arc<ServiceState>>,
    Json(body): Json<RefreshRequest>,
) -> Result<ApiDataSuccess<RefreshResponse>, ApiError> {
    let mut con = _state
        .redis_client
        .get_connection()
        .map_err(|e| ApiError::internal_server_error(Error::InternalNetworkError(e.to_string())))?;
    let username = con
        .get::<&String, String>(&body.refresh_token)
        .map_err(|_| ApiError::bad_request(Error::InvalidRequestTokenError()))?;

    if username != body.username {
        return Err(ApiError::unauthorized(Error::ValidationError(
            "The given User is not authorized to refresh the token".to_string(),
        )));
    }

    let new_access_token = generate_access_token(&username, &_state.jwt_secret)
        .map_err(|e| ApiError::internal_server_error(e))?;

    let new_refresh_token = generate_refresh_token();
    con.set_ex::<&String, &String, ()>(&new_refresh_token, &body.username, 60 * 60 * 24 * 10)
        .expect("Could not set refresh token in redis store.");
    con.del::<&String, ()>(&body.refresh_token)
        .map_err(|e| ApiError::internal_server_error(Error::InternalNetworkError(e.to_string())))?;

    Ok(ApiDataSuccess::create(RefreshResponse {
        username,
        access_token: new_access_token,
        refresh_token: new_refresh_token,
    }))
}

pub async fn logout(
    State(_state): State<Arc<ServiceState>>,
    Json(body): Json<RefreshRequest>,
) -> Result<ApiMessageSuccess, ApiError> {
    let mut con = _state
        .redis_client
        .get_connection()
        .map_err(|e| ApiError::internal_server_error(Error::InternalNetworkError(e.to_string())))?;

    let keys_deleted = con
        .del::<String, i8>(body.refresh_token)
        .map_err(|e| ApiError::internal_server_error(Error::InternalNetworkError(e.to_string())))?;

    if keys_deleted == 0 {
        return Ok(ApiMessageSuccess::create(
            "The user is already logged out from the server.".to_string(),
        ));
    }

    Ok(ApiMessageSuccess::create(
        "Successfully logout from the server.".to_string(),
    ))
}
