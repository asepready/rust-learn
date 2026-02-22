# rust-learn

Proyek belajar Rust — API HTTP dengan [Axum](https://github.com/tokio-rs/axum).

## Cepat mulai

```bash
cd api && cargo run
```

Server: **http://127.0.0.1:3000**

- `GET /` — selamat datang  
- `GET /health` — health check (JSON)  
- `GET /api/hello?name=Rust` — contoh endpoint JSON  
- **Swagger UI:** http://127.0.0.1:3000/swagger-ui/ (OpenAPI 3)  

## Dokumentasi

- [docs/README.md](docs/README.md) — panduan proyek & endpoint  
- [docs/API.md](docs/API.md) — spesifikasi API  
- [docs/WINDOWS.md](docs/WINDOWS.md) — **cara menjalankan di Windows** (termasuk mengatasi error linker)
