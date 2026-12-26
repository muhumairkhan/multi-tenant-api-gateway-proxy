use crate::{auth::Tenant, state::AppState};
use axum::body::Body;
use axum::http::{HeaderValue, StatusCode};
use axum::{
    Extension, Json,
    extract::{Path, Request, State},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use sqlx::{prelude::FromRow, query};

#[derive(Debug, FromRow, Serialize)]
struct Route {
    id: i32,
    path_prefix: String,
    upstream_url: String,
}

pub async fn proxy_handler(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Extension(tenant): Extension<Tenant>,
    req: Request,
) -> Result<Response, &'static str> {
    // collect path and query
    // path for matching route from db
    let path = req.uri().path();
    let query = req
        .uri()
        .query()
        .map(|q| format!("?{q}"))
        .unwrap_or_default();

    // fetch upstream url from db based on matching path
    let Some(route) = sqlx::query_as::<_, Route>("SELECT id, path_prefix, upstream_url FROM routes WHERE starts_with($1::text, path_prefix) ORDER by length(path_prefix) DESC LIMIT 1")
    .bind(&path)
    .fetch_optional(&state.db)
    .await
    .unwrap() else {
        return  Err("Upstream url not found/matched");        
    };

    // create target url to send request to
    let target = format!("{}{}{}", route.upstream_url, path, query);

    // extract headers,method, body from req for new upstream req
    let method = req.method().clone();
    let mut headers = req.headers().clone();
    headers.remove("x-api-key");
    headers.insert("x-tenant-id", HeaderValue::from(tenant.id));
    headers.insert(
        "x-tenant-name",
        HeaderValue::from_str(&tenant.name).unwrap(),
    );
    let body = axum::body::to_bytes(req.into_body(), 10 * 1024 * 1024)
        .await
        .unwrap();

    // send req to upstram url
    let upstream = state
        .http
        .request(method, target)
        .headers(headers)
        .body(body)
        .send()
        .await
        .unwrap();

    // return upstream status and headers back to client
    let status = upstream.status();
    let headers = upstream.headers().clone();
    let mut response = Response::new(Body::from_stream(upstream.bytes_stream()));
    *response.headers_mut() = headers;
    *response.status_mut() = status;

    Ok(response)
}
