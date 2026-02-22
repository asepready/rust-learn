//! Rust Learn API — library.
//!
//! Logika inti dan modul API; binary memakai `create_router` dan `run`.

pub mod config;
pub mod databases;
pub mod handlers;
pub mod models;
pub mod openapi;
pub mod routes;

pub use config::{Config, DatabaseKind};
pub use databases::{create_pool, run_migrations, setup_database};
pub use routes::create_router;

use axum::Router;
use std::net::SocketAddr;
use tokio::net::TcpListener;

/// Menjalankan server dengan router yang diberikan.
pub async fn run(router: Router, addr: SocketAddr) -> std::io::Result<()> {
    println!("Server berjalan di http://{}", addr);
    println!("Swagger UI: http://{}/swagger-ui/", addr);

    let listener = TcpListener::bind(addr).await?;
    axum::serve(listener, router).await?;
    Ok(())
}
