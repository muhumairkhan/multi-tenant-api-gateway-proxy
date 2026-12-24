use axum::{
    Extension, Json, extract::{Request, State}, response::{IntoResponse, Response},
};
use reqwest::StatusCode;
use crate::{auth::Tenant, state::AppState};

pub async fn proxy_handler(
    State(state): State<AppState>,
    Extension(tenant): Extension<Tenant>,
    req: Request,
) -> Response {
    (StatusCode::OK, Json(tenant)).into_response()
}
