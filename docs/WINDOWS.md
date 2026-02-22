# Cara menjalankan API di Windows

## 1. Prasyarat

- **Rust** sudah terpasang. Cek dengan:
  ```powershell
  rustc --version
  cargo --version
  ```
  Jika belum: unduh dari [rustup.rs](https://rustup.rs) dan jalankan instalernya.

## 2. Cek toolchain Rust

Cek toolchain yang dipakai:

```powershell
rustup show
```

- Jika tertulis **`x86_64-pc-windows-gnu`** → Anda pakai toolchain **GNU** (butuh MinGW, `dlltool.exe`).
- Jika tertulis **`x86_64-pc-windows-msvc`** → Anda pakai toolchain **MSVC** (butuh Visual Studio Build Tools atau `rust-lld`).

---

## 3. Mengatasi error build

### Error: `dlltool.exe` tidak ditemukan

Artinya Rust memakai toolchain **GNU** tapi MinGW/binutils belum lengkap atau tidak di PATH.

**Solusi: proyek ini sudah memaksa MSVC**

Di folder `api/` ada file **`rust-toolchain.toml`** sehingga saat Anda menjalankan `cargo` dari `api/`, Rust akan memakai toolchain **MSVC** (bukan GNU), dan error `dlltool` hilang.

1. Pastikan toolchain MSVC terpasang (rustup akan menawarkan memasang saat pertama kali):
   ```powershell
   rustup toolchain install stable-x86_64-pc-windows-msvc
   ```
2. Dari folder **api** jalankan:
   ```powershell
   cd C:\laragon\www\rust-learn\api
   cargo run
   ```
3. Jika muncul **`link.exe` not found**, pasang [Build Tools for Visual Studio](https://aka.ms/vs/17/release/vs_BuildTools.exe) dengan workload **"Desktop development with C++"**, lalu coba lagi.

**Alternatif (tetap pakai GNU di luar proyek ini):** Pasang MSYS2, lalu di **MSYS2 terminal** jalankan:
```bash
pacman -S mingw-w64-ucrt-x86_64-toolchain
```
Lalu tambahkan `C:\msys64\ucrt64\bin` (atau path instalasi MSYS2 Anda) ke **PATH** Windows, dan pastikan toolchain aktif: `rustup default stable-x86_64-pc-windows-gnu`.

---

### Error: `link.exe` tidak ditemukan

Jika saat `cargo run` muncul error **"linker `link.exe` not found"**, pilih salah satu:

### Opsi A: Pasang Visual Studio Build Tools (paling gampang)

1. Unduh: [Build Tools for Visual Studio](https://visualstudio.microsoft.com/visual-cpp-build-tools/)  
   Atau langsung: [vs_BuildTools.exe](https://aka.ms/vs/17/release/vs_BuildTools.exe)
2. Jalankan installer, centang workload: **"Desktop development with C++"**.
3. Selesai instalasi → **tutup lalu buka lagi terminal** (atau restart PC).
4. Lanjut ke [Langkah 4](#4-menjalankan-api).

### Opsi B: Pakai linker LLD (tanpa Visual Studio)

Proyek ini sudah punya konfigurasi pakai `rust-lld.exe`. Agar bisa dipakai:

1. Cari lokasi `rust-lld.exe` (biasanya di folder toolchain Rust), contoh:
   ```
   %USERPROFILE%\.rustup\toolchains\stable-x86_64-pc-windows-msvc\lib\rustlib\x86_64-pc-windows-msvc\bin\
   ```
2. Tambahkan folder itu ke **PATH** Windows (System Properties → Environment Variables → Path → Edit → New).
3. Atau di **PowerShell** (hanya untuk sesi saat ini):
   ```powershell
   $rustlib = "$env:USERPROFILE\.rustup\toolchains\stable-x86_64-pc-windows-msvc\lib\rustlib\x86_64-pc-windows-msvc\bin"
   $env:PATH = "$rustlib;$env:PATH"
   ```
4. Lanjut ke [Langkah 4](#4-menjalankan-api).

Jika tetap gagal, gunakan **Opsi A** (Build Tools).

---

## 4. Menjalankan API

1. Buka **PowerShell** atau **Command Prompt**.
2. Masuk ke folder proyek dan subfolder `api`:
   ```powershell
   cd C:\laragon\www\rust-learn\api
   ```
3. Jalankan server:
   ```powershell
   cargo run
   ```
4. Tunggu sampai muncul:
   ```
   Server berjalan di http://127.0.0.1:3000
   Swagger UI: http://127.0.0.1:3000/swagger-ui/
   ```

## 5. Mengakses API

- **Beranda:** http://127.0.0.1:3000  
- **Health check:** http://127.0.0.1:3000/health  
- **Contoh endpoint:** http://127.0.0.1:3000/api/hello?name=Rust  
- **Swagger UI (dokumentasi):** http://127.0.0.1:3000/swagger-ui/  

Buka salah satu link di atas di browser (Chrome, Edge, dll.).

---

## Ringkasan perintah

```powershell
cd C:\laragon\www\rust-learn\api
cargo run
```

Lalu buka **http://127.0.0.1:3000/swagger-ui/** di browser.
