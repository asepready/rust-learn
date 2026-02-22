//! Entry point — orchestration saja.

use api::{create_router, run, setup_database, Config};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let _ = dotenvy::dotenv(); // muat .env jika ada
    let config = Config::from_env();
    if let Err(e) = setup_database(&config).await {
        eprintln!("Database: {}", e);
        std::process::exit(1);
    }
    let app = create_router();
    run(app, config.addr).await
}
