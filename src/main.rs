mod auth;
mod config;
mod errors;
mod state;

use crate::auth::Tenant;
use crate::errors::GatewayError;
use crate::state::AppState;
use axum::Extension;
use axum::Json;
use axum::Router;
use axum::extract::State;
use axum::response::{IntoResponse, Response};
use axum::routing::{any, get, post};
use config::AppConfig;
use reqwest::StatusCode;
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

    let protected =
        Router::new()
            .route("/user", any(handle_user))
            .layer(axum::middleware::from_fn_with_state(
                state.clone(),
                auth::require_api_key,
            ));

    let app = Router::new()
        .route("/health", get(check_health))
        .merge(protected)
        .with_state(state);

    let listener = TcpListener::bind((config.host.as_str(), config.port))
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();

    println!("DB ready!");
}

async fn handle_user(Extension(tenant): Extension<Tenant>) -> Response {
    (StatusCode::OK, Json(tenant)).into_response()
}

async fn check_health(State(state): State<AppState>) -> Result<&'static str, GatewayError> {
    sqlx::query("SELECT 1").execute(&state.db).await?;

    Ok("ok")
}
