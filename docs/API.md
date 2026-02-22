# Spesifikasi API — Rust Learn

## Base URL

```
http://127.0.0.1:3000
```

## OpenAPI 3 & Swagger UI

- **Swagger UI (dokumentasi interaktif):** [http://127.0.0.1:3000/swagger-ui/](http://127.0.0.1:3000/swagger-ui/)
- **OpenAPI 3 JSON:** [http://127.0.0.1:3000/api-docs/openapi.json](http://127.0.0.1:3000/api-docs/openapi.json)

Spesifikasi OpenAPI dihasilkan dari kode (utoipa) dan dilayani otomatis oleh server.

## CORS

Semua origin, method, dan header diizinkan (kembangkan untuk production).

---

## Endpoints

### GET /

Pesan selamat datang (plain text).

**Response:** `200 OK`  
**Body:** string

---

### GET /health

Health check untuk monitoring.

**Response:** `200 OK`  
**Content-Type:** `application/json`

**Body:**
```json
{
  "status": "ok",
  "service": "rust-learn-api"
}
```

---

### GET /api/hello

Mengembalikan salam. Nama bisa dikirim lewat query string.

**Query parameters:**

| Name  | Type   | Wajib | Deskripsi     |
|-------|--------|-------|---------------|
| name  | string | Tidak | Nama (default: "World") |

**Response:** `200 OK`  
**Content-Type:** `application/json`

**Body:**
```json
{
  "message": "Hello, <name>!"
}
```

**Contoh:**
- `GET /api/hello` → `{"message":"Hello, World!"}`
- `GET /api/hello?name=Rust` → `{"message":"Hello, Rust!"}`
