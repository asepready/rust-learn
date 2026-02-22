//! Handler untuk route umum: root, health, hello.

use axum::{extract::Query, response::IntoResponse, Json};

use crate::models::{HealthResponse, HelloQuery, HelloResponse};

/// Root — pesan selamat datang.
#[utoipa::path(
    get,
    path = "/",
    tag = "General",
    responses((status = 200, description = "Pesan selamat datang (plain text)"))
)]
pub async fn root() -> &'static str {
    "Rust Learn API — selamat datang. Coba GET /health, GET /api/hello, dan GET /swagger-ui"
}

/// Health check untuk monitoring.
#[utoipa::path(
    get,
    path = "/health",
    tag = "General",
    responses((status = 200, description = "Status layanan", body = HealthResponse))
)]
pub async fn health() -> impl IntoResponse {
    Json(HealthResponse {
        status: "ok".to_string(),
        service: "rust-learn-api".to_string(),
    })
}

/// Hello — salam dengan query name opsional.
#[utoipa::path(
    get,
    path = "/api/hello",
    tag = "General",
    params(HelloQuery),
    responses((status = 200, description = "Pesan salam", body = HelloResponse))
)]
pub async fn hello(Query(query): Query<HelloQuery>) -> impl IntoResponse {
    let name = query.name.as_deref().unwrap_or("World");
    Json(HelloResponse {
        message: format!("Hello, {}!", name),
    })
}
