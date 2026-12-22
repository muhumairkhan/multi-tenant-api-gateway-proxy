mod config;
mod errors;
mod state;

use std::os::linux::raw::stat;

use crate::errors::GatewayError;
use crate::state::AppState;
use axum::Router;
use axum::extract::State;
use axum::routing::{get, post};
use config::AppConfig;
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;

#[tokio::main(flavor = "multi_thread")]
async fn main() {
    let config = AppConfig::from_env();

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await
        .unwrap();
    sqlx::migrate!("./migrations/").run(&pool).await.unwrap();

    let state = AppState::new(pool);

    let app = Router::new()
        .route("/health", get(check_health))
        .with_state(state);

    let listener = TcpListener::bind((config.host.as_str(), config.port))
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();

    println!("DB ready!");
}

async fn check_health(State(state): State<AppState>) -> Result<&'static str, GatewayError> {
    sqlx::query("SELECT 1").execute(&state.db).await?;

    Ok("ok")
}
