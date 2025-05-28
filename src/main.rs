mod api;
mod utils;
mod models;

use axum::Router;
use axum::routing::get;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let app = Router::new().route("/", get(index));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8020").await?;

    axum::serve(listener, app).await?;
    Ok(())
}

async fn index() -> &'static str {
    "Hello World"
}
