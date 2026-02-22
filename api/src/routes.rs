//! Definisi route dan penggabungan Router.

use axum::{
    routing::get,
    Router,
};
use tower_http::cors::{Any, CorsLayer};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::handlers::general;
use crate::openapi::ApiDoc;

/// Membuat Router aplikasi: API routes + Swagger UI + CORS.
pub fn create_router() -> Router {
    let swagger_router: Router = SwaggerUi::new("/swagger-ui")
        .url("/api-docs/openapi.json", ApiDoc::openapi())
        .into();

    Router::new()
        .route("/", get(general::root))
        .route("/health", get(general::health))
        .route("/api/hello", get(general::hello))
        .merge(swagger_router)
        .layer(CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any))
}
