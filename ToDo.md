# ToDo & Yang Telah Dilakukan

## Yang telah dilakukan

### Struktur proyek

Mengikuti [best practices struktur Rust](https://www.djamware.com/post/rust-project-structure-and-best-practices-for-clean-scalable-code): pemisahan concern, library + binary, modul per domain.

```
rust-learn/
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

### Konfigurasi database & migrasi (MySQL / PostgreSQL / SQLite)

1. **Dependency (`api/Cargo.toml`)**
   - Menambah **sqlx** dengan fitur: `runtime-tokio`, `migrate`, `any`, `mysql`, `postgres`, `sqlite`.
   - Menambah **dotenvy** untuk memuat file `.env`.

2. **Konfigurasi (`api/src/config.rs`)**
   - Enum **`DatabaseKind`**: `Sqlite`, `Postgres`, `Mysql` (deteksi otomatis dari scheme URL).
   - **`Config`** punya field `database_url: Option<String>`.
   - **`Config::from_env()`** membaca env: `DATABASE_URL`, `HOST`, `PORT`.
   - **`Config::database_kind()`** mengembalikan jenis database dari URL.

3. **Migrasi per database**
   - **`api/migrations/postgres/001_initial.sql`** — tabel `example` (id SERIAL, name, created_at).
   - **`api/migrations/mysql/001_initial.sql`** — tabel `example` (id AUTO_INCREMENT, name, created_at).
   - **`api/migrations/sqlite/001_initial.sql`** — tabel `example` (id AUTOINCREMENT, name, created_at).
   - Folder migrasi dipilih otomatis sesuai `DATABASE_URL` saat startup.

4. **Modul database (`api/src/db.rs`)**
   - **`create_pool(url)`** — membuat `AnyPool` dari URL (satu API untuk ketiga DB).
   - **`run_migrations(pool, kind)`** — menjalankan migrasi dari `migrations/<postgres|mysql|sqlite>/`.
   - **`setup_database(config)`** — jika `DATABASE_URL` ada: buat pool, jalankan migrasi, return `Option<AnyPool>`.

5. **Startup (`api/src/main.rs`)**
   - Memanggil `dotenvy::dotenv()` agar variabel dari `.env` terbaca.
   - Menggunakan `Config::from_env()`.
   - Memanggil `setup_database(&config)` sebelum server; jika tidak ada `DATABASE_URL`, aplikasi tetap jalan tanpa DB.

6. **Dokumentasi & env**
   - **`api/.env.example`** — contoh `DATABASE_URL` untuk SQLite, PostgreSQL, MySQL.
   - **`docs/README.md`** — tambah bagian "Database" dan "Konfigurasi", struktur proyek diperbarui (db, migrations).

7. **Ekspos di library (`api/src/lib.rs`)**
   - `pub mod db`, `pub use config::DatabaseKind`, `pub use db::{create_pool, run_migrations, setup_database}`.

---

### Cara pakai database

1. Salin `api/.env.example` → `api/.env`.
2. Set salah satu di `.env`:
   - SQLite: `DATABASE_URL=sqlite:data.db`
   - PostgreSQL: `DATABASE_URL=postgres://user:password@localhost:5432/rust_learn`
   - MySQL: `DATABASE_URL=mysql://user:password@localhost:3306/rust_learn`
3. Jalankan: `cd api && cargo run` — migrasi dijalankan otomatis.

---

## ToDo (rencana berikut)

- [ ] Inject `AnyPool` ke Axum (extension/layer) agar handler bisa akses DB.
- [ ] (Opsional) Health check yang cek koneksi DB.
- [ ] (Opsional) CRUD contoh memakai tabel `example`.
