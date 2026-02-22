//! Model / DTO untuk request & response API.

pub mod health;
pub mod hello;

pub use health::HealthResponse;
pub use hello::{HelloQuery, HelloResponse};
