mod config;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool};
use uuid::Uuid;
use config::AppConfig;

#[derive(Serialize, Debug, sqlx::FromRow)]
struct User {
    id: Uuid,
    name: String,
    email: String,
}

#[derive(Deserialize, Debug)]
struct CreateUser {
    name: String,
    email: String,
}

#[tokio::main(flavor = "multi_thread")]
async fn main() {

    let config = AppConfig::from_env();
    println!("{:?}", config);

    let url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| String::from("postgres://postgres:pass@localhost:5433/social"));

    let db = PgPoolOptions::new()
        .max_connections(15)
        .connect(&url)
        .await
        .unwrap();

    // create session_store

    // migrate session store (clone of db)

    // create session_manager_layer with session store

    // add route_layer() to protected routes

    // add layer(session_layer) to merged layers

    sqlx::migrate!("./migrations/").run(&db).await.unwrap();

    let app = Router::new()
        .route("/users", get(get_users))
        .route("/user", post(create_user))
        .with_state(db);

    let tcp = tokio::net::TcpListener::bind("127.0.0.2:9090")
        .await
        .unwrap();

    axum::serve(tcp, app).await.unwrap();

    println!("DB ready!");
}

async fn get_users(State(db): State<PgPool>) -> Result<Json<Vec<User>>, StatusCode> {
    let users = sqlx::query_as::<_, User>("SELECT id, name, email from users")
        .fetch_all(&db)
        .await
        .map_err(|e| StatusCode::SERVICE_UNAVAILABLE)?;

    Ok(Json(users))
}

async fn create_user(
    State(db): State<PgPool>,
    Json(payload): Json<CreateUser>,
) -> Result<Json<User>, StatusCode> {
    let user = sqlx::query_as::<_, User>("INSERT INTO users(id,name,email) VALUES($1, $2, $3)")
        .bind(Uuid::new_v4())
        .bind(payload.name)
        .bind(payload.email)
        .fetch_one(&db)
        .await
        .map_err(|e| StatusCode::SERVICE_UNAVAILABLE)?;

    Ok(Json(user))
}
