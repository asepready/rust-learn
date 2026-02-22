//! Koneksi database dan migrasi (MySQL / PostgreSQL / SQLite).

use sqlx::any::{AnyPool, AnyPoolOptions};
use sqlx::migrate::Migrator;

use crate::config::{Config, DatabaseKind};

/// Membuat connection pool dari URL (mysql://, postgres://, sqlite:).
pub async fn create_pool(database_url: &str) -> Result<AnyPool, sqlx::Error> {
    AnyPoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await
}

/// Menjalankan migrasi sesuai jenis database.
/// Path migrasi: `migrations/postgres`, `migrations/mysql`, atau `migrations/sqlite`.
pub async fn run_migrations(pool: &AnyPool, kind: DatabaseKind) -> Result<(), sqlx::migrate::MigrateError> {
    let migrations_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("migrations")
        .join(match kind {
            DatabaseKind::Postgres => "postgres",
            DatabaseKind::Mysql => "mysql",
            DatabaseKind::Sqlite => "sqlite",
        });
    let migrator = Migrator::new(migrations_dir).await?;
    migrator.run(pool).await?;
    Ok(())
}

/// Jika `config` punya `database_url`, buat pool dan jalankan migrasi.
/// Mengembalikan `Some(pool)` bila sukses, `None` bila tidak ada URL.
pub async fn setup_database(config: &Config) -> Result<Option<AnyPool>, Box<dyn std::error::Error + Send + Sync>> {
    let Some(ref url) = config.database_url else {
        return Ok(None);
    };
    let pool = create_pool(url).await?;
    let kind = config.database_kind().unwrap_or(DatabaseKind::Sqlite);
    run_migrations(&pool, kind).await?;
    Ok(Some(pool))
}
