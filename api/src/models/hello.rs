//! Schema untuk endpoint hello.

use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

#[derive(Serialize, ToSchema)]
pub struct HelloResponse {
    /// Pesan salam.
    #[schema(example = "Hello, World!")]
    pub message: String,
}

#[derive(Deserialize, IntoParams, ToSchema)]
pub struct HelloQuery {
    /// Nama untuk disapa (opsional).
    #[schema(example = "Rust")]
    pub name: Option<String>,
}
