//! API belajar Rust — server HTTP dengan Axum + OpenAPI 3 & Swagger UI.

use axum::{
    extract::Query,
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use utoipa::{OpenApi, ToSchema, IntoParams};
use utoipa_swagger_ui::SwaggerUi;

// --- Schema untuk OpenAPI ---

#[derive(Serialize, ToSchema)]
struct HealthResponse {
    /// Status layanan
    #[schema(example = "ok")]
    status: String,
    /// Nama layanan
    #[schema(example = "rust-learn-api")]
    service: String,
}

#[derive(Serialize, ToSchema)]
struct HelloResponse {
    /// Pesan salam
    #[schema(example = "Hello, World!")]
    message: String,
}

#[derive(Deserialize, IntoParams, ToSchema)]
struct HelloQuery {
    /// Nama untuk disapa (opsional)
    #[schema(example = "Rust")]
    name: Option<String>,
}

// --- Handler ---

/// Root — pesan selamat datang.
#[utoipa::path(
    get,
    path = "/",
    tag = "General",
    responses((status = 200, description = "Pesan selamat datang (plain text)"))
)]
async fn root() -> &'static str {
    "Rust Learn API — selamat datang. Coba GET /health, GET /api/hello, dan GET /swagger-ui"
}

/// Health check untuk monitoring.
#[utoipa::path(
    get,
    path = "/health",
    tag = "General",
    responses((status = 200, description = "Status layanan", body = HealthResponse))
)]
async fn health() -> impl IntoResponse {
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
async fn hello(Query(query): Query<HelloQuery>) -> impl IntoResponse {
    let name = query.name.as_deref().unwrap_or("World");
    Json(HelloResponse {
        message: format!("Hello, {}!", name),
    })
}

// --- OpenAPI doc ---

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Rust Learn API",
        version = "0.1.0",
        description = "API belajar Rust dengan Axum. Dokumentasi interaktif via Swagger UI."
    ),
    paths(root, health, hello),
    components(schemas(HealthResponse, HelloResponse, HelloQuery))
)]
struct ApiDoc;

#[tokio::main]
async fn main() {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let swagger_router: Router = SwaggerUi::new("/swagger-ui")
        .url("/api-docs/openapi.json", ApiDoc::openapi())
        .into();

    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/api/hello", get(hello))
        .merge(swagger_router)
        .layer(cors);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Server berjalan di http://{}", addr);
    println!("Swagger UI: http://{}/swagger-ui/", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind");
    axum::serve(listener, app).await.expect("serve");
}
