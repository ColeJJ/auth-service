mod api;
mod models;
mod utils;

use axum::Router;
use axum::routing::get;
use dotenv::dotenv;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::env;
use std::sync::Arc;

struct ServiceState {
    db_pool: PgPool,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    dotenv().ok();

    let db_host = env::var("DB_HOST").unwrap_or_else(|_| "db".to_string());
    let db_port = env::var("DB_PORT").unwrap_or_else(|_| "5431".to_string());
    let db_name = env::var("DB_NAME").unwrap_or_else(|_| "auth_db".to_string());
    let db_user = env::var("DB_USER").unwrap_or_else(|_| "admin".to_string());
    let db_password = env::var("DB_PASSWORD").unwrap_or_else(|_| "db_pw".to_string());

    let db_url = format!(
        "postgresql://{}:{}@{}:{}/{}",
        db_user, db_password, db_host, db_port, db_name
    );

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await
        .expect("Cannot connect to db.");

    let service_state = Arc::new(ServiceState { db_pool: pool });

    let app = Router::new()
        .route("/", get(index))
        .with_state(service_state);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8020").await?;

    axum::serve(listener, app).await?;
    Ok(())
}

async fn index() -> &'static str {
    "Hello World"
}
