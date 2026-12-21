mod config;

use axum::Router;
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

    let app = Router::new()
        .route("/api/user", get(handle_user))
        .with_state(pool);

    let listener = TcpListener::bind((config.host.as_str(), config.port))
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();

    println!("DB ready!");
}

async fn handle_user() {
    println!("Handle user api");
}
