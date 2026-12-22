use reqwest::Client;
use sqlx::{PgPool, Pool, Postgres};

#[derive(Debug, Clone)]
pub struct AppState {
    pub db: PgPool,
    pub http: Client,
}

impl AppState {
    pub fn new(db: Pool<Postgres>) -> Self {
        let http = Client::builder().build().unwrap();
        Self { db, http }
    }
}
