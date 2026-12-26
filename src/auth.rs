use axum::{
    extract::{Path, Request, State},
    middleware::Next,
};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, FromRow, Clone, Serialize)]
pub struct Tenant {
    pub id: i32,
    pub name: String,
}

use crate::state::AppState;

pub async fn require_api_key(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    mut req: Request,
    next: Next,
) -> Result<axum::response::Response, &'static str> {
    println!("id: {:?}", id);
    let Some(api_key) = req
        .headers()
        .get("x-api-key")
        .and_then(|x| x.to_str().ok())
        .map(|x| String::from(x))
    else {
        return Err("Api key not provided");
    };

    let Some(tenant) = sqlx::query_as::<_, Tenant>("SELECT id, name FROM tenants WHERE api_key=$1")
        .bind(api_key)
        .fetch_optional(&state.db)
        .await
        .unwrap()
    else {
        return Err("Tenant not found");
    };

    println!("{:?}", tenant);

    req.extensions_mut().insert(tenant);

    Ok(next.run(req).await)
}
