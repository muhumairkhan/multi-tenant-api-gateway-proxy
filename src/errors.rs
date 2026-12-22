use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

pub struct GatewayError(pub sqlx::Error);

impl From<sqlx::Error> for GatewayError {
    fn from(err: sqlx::Error) -> Self {
        Self(err)
    }
}

impl IntoResponse for GatewayError {
    fn into_response(self) -> Response {
        eprintln!("Database error: {:?}", self.0);
        (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error").into_response()
    }
}
