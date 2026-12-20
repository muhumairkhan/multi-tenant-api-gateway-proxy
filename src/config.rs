use std::env::var;

#[derive(Debug)]
pub struct AppConfig {
    pub database_url: String,
    pub host: String,
    pub port: u16,
    pub admin_token: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();

        let database_url = var("DATABASE_URL")
            .unwrap_or_else(|_| String::from("postgres://postgres:pass@localhost:5433/social"));

        let host = var("HOST").unwrap_or_else(|_| String::from("127.0.0.2"));

        let port = var("PORT")
            .ok()
            .and_then(|x| x.parse().ok())
            .unwrap_or(8080);

        let admin_token =
            var("ADMIN_TOKEN").unwrap_or_else(|_| String::from("super-secret-admin-token"));

        Self {
            database_url,
            host,
            port,
            admin_token,
        }
    }
}
