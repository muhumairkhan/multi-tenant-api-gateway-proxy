use axum::{
    extract::{Request, State},
    middleware::Next,
};
use sqlx::prelude::FromRow;

#[derive(Debug, FromRow, Clone, Copy)]
struct Tenant {
    id: uuid::Uuid,
    name: String
}


use crate::state::AppState;

async fn auth_with_key(State(state): State<AppState>, req: Request, next: Next) -> Result<axum::response::Response, &'static str> {
    let Some(api_key) = req
        .headers()
        .get("x-tenant-id")
        .and_then(|x| x.to_str().ok()).map(|x| String::from(x)) 
    else {
        return Err("Header not found");
    };

    let Some(tenant) = sqlx::query_as::<_, Tenant>("SELECT id, name FROM tenants WHERE api_key=$1").bind(api_key).fetch_optional(&state.db).await.unwrap_or_else(|| {
        return Err("Api key not found");
    }) else {
        return Err("Tenant not found");
    };

    req.extensions_mut().insert(tenant);

    Ok(next.run(req).await)
}
