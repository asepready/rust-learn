# Dokumentasi API — Rust Learn

Proyek ini adalah API HTTP dengan **Rust** menggunakan [Axum](https://github.com/tokio-rs/axum), dengan **OpenAPI 3** dan **Swagger UI** terintegrasi ([utoipa](https://docs.rs/utoipa) + [utoipa-swagger-ui](https://docs.rs/utoipa-swagger-ui)).

## Persyaratan

- [Rust](https://www.rust-lang.org/tools/install) (rustup, cargo)
- Terminal/CMD/PowerShell

## Menjalankan server

```bash
cd api
cargo run
```

Server berjalan di **http://127.0.0.1:3000**.

### Swagger UI (OpenAPI 3)

Dokumentasi interaktif API tersedia di:

- **http://127.0.0.1:3000/swagger-ui/**

Spesifikasi OpenAPI 3 (JSON) dilayani di:

- **http://127.0.0.1:3000/api-docs/openapi.json**

### Konfigurasi (opsional)

- **HOST** — IP bind (default: `127.0.0.1`)
- **PORT** — Port (default: `3000`)
- **DATABASE_URL** — Jika diset, koneksi ke database dan migrasi dijalankan saat startup. Jenis DB dideteksi dari URL:
  - `sqlite:data.db` → SQLite
  - `postgres://user:pass@host:5432/db` → PostgreSQL
  - `mysql://user:pass@host:3306/db` → MySQL / MariaDB

Salin `api/.env.example` ke `api/.env` dan sesuaikan.

## Database (MySQL / PostgreSQL / SQLite)

Satu codebase mendukung tiga database. Set **DATABASE_URL** lalu jalankan:

```bash
cd api
cargo run
```

Migrasi dijalankan otomatis; folder migrasi dipilih dari scheme URL:

- `migrations/postgres/` — PostgreSQL
- `migrations/mysql/` — MySQL
- `migrations/sqlite/` — SQLite

Contoh isi migrasi: tabel `example` (id, name, created_at). Tambah file `NNN_nama.sql` di folder yang sesuai.

## Endpoint

| Method | Path         | Deskripsi                   |
| ------ | ------------ | --------------------------- |
| GET    | `/`          | Pesan selamat datang        |
| GET    | `/health`    | Health check (JSON)         |
| GET    | `/api/hello` | Hello dengan query `?name=` |

### Contoh request

**Root**

```http
GET http://127.0.0.1:3000/
```

**Health check**

```http
GET http://127.0.0.1:3000/health
```

Response contoh:

```json
{ "status": "ok", "service": "rust-learn-api" }
```

**Hello (opsional: query `name`)**

```http
GET http://127.0.0.1:3000/api/hello
GET http://127.0.0.1:3000/api/hello?name=Rust
```

Response contoh:

```json
{ "message": "Hello, Rust!" }
```

## Struktur proyek

Mengikuti [best practices struktur Rust](https://www.djamware.com/post/rust-project-structure-and-best-practices-for-clean-scalable-code): pemisahan concern, library + binary, modul per domain.

```
├── api/
│   ├── Cargo.toml
│   ├── .env.example               # Contoh env (DATABASE_URL, HOST, PORT)
│   └── src/
│       ├── main.rs                # Entry point (tipis)
│       ├── lib.rs                 # Ekspos modul & run()
│       ├── config.rs              # Konfigurasi (addr, database_url)
│       ├── databases/             # Pool + migrasi (sqlx AnyPool)
│       │   └── migrations/        # SQL per database
│       │       ├── postgres/      # *.sql untuk PostgreSQL
│       │       ├── mysql/         # *.sql untuk MySQL
│       │       └── sqlite/        # *.sql untuk SQLite
│       ├── models/                # DTO / schema (health, hello)
│       ├── handlers/              # Handler HTTP per domain
│       ├── openapi.rs             # OpenAPI 3 spec (ApiDoc)
│       └── routes.rs              # Router + Swagger UI + CORS
└── docs/
```

- **models/** — struct request/response + `ToSchema` untuk OpenAPI.
- **handlers/** — satu file per domain (general, nanti bisa `users`, `todos`, dll.).
- **routes.rs** — kumpulan route dan middleware.
- **lib.rs** — logic reusable; **main.rs** hanya panggil `create_router()` dan `run()`.

## Dependensi utama

- **axum** — web framework
- **tokio** — runtime async
- **serde** / **serde_json** — serialisasi JSON
- **tower-http** — middleware (CORS)
- **utoipa** — generasi OpenAPI 3 dari kode (schema & path)
- **utoipa-swagger-ui** — Swagger UI untuk Axum
- **sqlx** — database async (MySQL, PostgreSQL, SQLite) + migrasi

## Langkah berikutnya

- Tambah domain baru: buat `handlers/<domain>.rs` dan `models/<domain>.rs`, daftarkan di `routes.rs` dan `openapi.rs`.
- Tambah `errors.rs` dengan tipe error terpusat (mis. pakai `thiserror`) dan `Result<T, AppError>` di handler.
- Tambah config dari env (`.env` / `config.toml`) dan logging (`tracing`).
