//! OpenAPI 3 spec & Swagger UI.

use utoipa::OpenApi;

use crate::handlers::general;
use crate::models::{HealthResponse, HelloQuery, HelloResponse};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Rust Learn API",
        version = "0.1.0",
        description = "API belajar Rust dengan Axum. Dokumentasi interaktif via Swagger UI."
    ),
    paths(general::root, general::health, general::hello),
    components(schemas(HealthResponse, HelloResponse, HelloQuery))
)]
pub struct ApiDoc;
