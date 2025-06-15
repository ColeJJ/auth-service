mod api;
mod models;
mod services;
mod utils;

use crate::api::auth_handlers::{login, logout, refresh, validate};
use axum::Router;
use axum::routing::{get, post};
use std::sync::Arc;

struct ServiceState {
    http_client: reqwest::Client,
    redis_client: redis::Client,
    jwt_secret: String,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let service_state = Arc::new(ServiceState {
        http_client: reqwest::Client::new(),
        redis_client: redis::Client::open(
            std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1/".to_string()),
        )
        .expect("Could not connect to redis client."),
        jwt_secret: "secret".to_string(),
    });

    let app = Router::new()
        .route("/", get(index))
        .route("/api/v1/login", post(login))
        .route("/api/v1/logout", post(logout))
        .route("/api/v1/refresh", post(refresh))
        .route("/api/v1/validate", get(validate))
        .with_state(service_state);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8020").await?;

    axum::serve(listener, app).await?;
    Ok(())
}

async fn index() -> &'static str {
    "Hello World"
}
