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

## Endpoint

| Method | Path           | Deskripsi                    |
|--------|----------------|------------------------------|
| GET    | `/`            | Pesan selamat datang         |
| GET    | `/health`      | Health check (JSON)          |
| GET    | `/api/hello`   | Hello dengan query `?name=`  |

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
{"status":"ok","service":"rust-learn-api"}
```

**Hello (opsional: query `name`)**
```http
GET http://127.0.0.1:3000/api/hello
GET http://127.0.0.1:3000/api/hello?name=Rust
```
Response contoh:
```json
{"message":"Hello, Rust!"}
```

## Struktur proyek

```
rust-learn/
├── api/                # Proyek API
│   ├── Cargo.toml      # Dependensi & metadata
│   └── src/
│       └── main.rs     # Entry point & handler
└── docs/               # Dokumentasi (folder ini)
```

## Dependensi utama

- **axum** — web framework
- **tokio** — runtime async
- **serde** / **serde_json** — serialisasi JSON
- **tower-http** — middleware (CORS)
- **utoipa** — generasi OpenAPI 3 dari kode (schema & path)
- **utoipa-swagger-ui** — Swagger UI untuk Axum

## Langkah berikutnya

- Tambah route dan handler baru di `api/src/main.rs`
- Pisahkan handler ke modul (mis. `api/src/handlers.rs`, `api/src/routes.rs`)
- Tambah validasi, error handling, atau koneksi database
