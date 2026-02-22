//! Schema untuk endpoint health.

use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct HealthResponse {
    /// Status layanan.
    #[schema(example = "ok")]
    pub status: String,
    /// Nama layanan.
    #[schema(example = "rust-learn-api")]
    pub service: String,
}
