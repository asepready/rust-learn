//! Konfigurasi aplikasi.

use std::net::SocketAddr;

/// Jenis database (untuk pilih folder migrasi yang sesuai).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DatabaseKind {
    #[default]
    Sqlite,
    Postgres,
    Mysql,
}

impl DatabaseKind {
    /// Deteksi dari URL: `postgres://`, `mysql://`, atau `sqlite:`.
    pub fn from_url(url: &str) -> Self {
        let url = url.trim().to_lowercase();
        if url.starts_with("postgres://") || url.starts_with("postgresql://") {
            DatabaseKind::Postgres
        } else if url.starts_with("mysql://") || url.starts_with("mariadb://") {
            DatabaseKind::Mysql
        } else {
            DatabaseKind::Sqlite
        }
    }
}

/// Konfigurasi server.
#[derive(Debug, Clone)]
pub struct Config {
    /// Alamat bind (host:port).
    pub addr: SocketAddr,
    /// URL koneksi database (env: `DATABASE_URL`).
    /// Contoh: `sqlite:data.db`, `postgres://user:pass@localhost/db`, `mysql://user:pass@localhost/db`
    pub database_url: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            addr: ([127, 0, 0, 1], 3000).into(),
            database_url: None,
        }
    }
}

impl Config {
    pub fn new(host: [u8; 4], port: u16) -> Self {
        Self {
            addr: (host, port).into(),
            database_url: None,
        }
    }

    /// Muat dari environment: `DATABASE_URL` (opsional), `HOST`, `PORT`.
    pub fn from_env() -> Self {
        let host: [u8; 4] = std::env::var("HOST")
            .ok()
            .and_then(|s| {
                s.parse::<std::net::Ipv4Addr>().ok().map(|a| a.octets())
            })
            .unwrap_or([127, 0, 0, 1]);
        let port: u16 = std::env::var("PORT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(3000);
        let database_url = std::env::var("DATABASE_URL").ok();
        Self {
            addr: (host, port).into(),
            database_url,
        }
    }

    /// Jenis database dari URL (hanya valid jika `database_url` ada).
    pub fn database_kind(&self) -> Option<DatabaseKind> {
        self.database_url
            .as_deref()
            .map(DatabaseKind::from_url)
    }
}
