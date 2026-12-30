# Panduan Deployment Production — Portal Resmi BAPPERIDA Kabupaten Pringsewu

Dokumen ini disiapkan untuk tim **Diskominfo Kabupaten Pringsewu** dalam proses deployment & uji keamanan (pentest / CSIRT) portal resmi **BAPPERIDA Kabupaten Pringsewu** (`https://bapperida.pringsewukab.go.id/`).

---

## 1. Spesifikasi Stack & Prasyarat Server (Linux Ubuntu/Debian)
- **Backend**: Rust (`laravel-rust` v0.5 / Axum + Tokio) — single compiled native binary
- **Frontend**: Vue 3 + Inertia.js + TypeScript + Tailwind CSS v4 (dibuild statis via Vite+ ke `public/build/`)
- **Database**: MariaDB 10.6+ (UTF8MB4, 100% UUID Primary Key + kolom audit ISO)
- **Cache / Session**: Redis 6+ (opsional; dapat fallback ke `database` jika Redis belum dipasang)
- **Web Server**: Nginx (HTTPS TLS 1.2/1.3)

Prasyarat build di server:
- Rust toolchain (`rustup` / `cargo` stable)
- Node.js 20+ & `npm` (hanya diperlukan saat `npm run build`, tidak perlu Node saat runtime)
- MariaDB Server & Nginx

---

## 2. Langkah Deployment Cepat

### A. Clone Repository & Siapkan `.env`
```bash
cd /var/www
git clone git@github.com:wahyusmktel/Website-Bapperida-Pringsewu-RUST.git web-bapperida-rust
cd /var/www/web-bapperida-rust
cp .env.example .env
```
Edit `.env` dan pastikan:
- `APP_ENV=production`
- `APP_DEBUG=false`
- `APP_URL=https://bapperida.pringsewukab.go.id`
- `APP_KEY=` diisi kunci acak 32-byte (`openssl rand -base64 32`)
- `DATABASE_URL=mariadb://<user>:<pass>@127.0.0.1:3306/<nama_db>`
- `SESSION_ENCRYPT=true` dan `SESSION_SECURE_COOKIE=true`

### B. Build Frontend & Backend Release
```bash
npm ci
npm run build
cargo build --release
```

### C. Migrasi atau Import Database MariaDB
- **Opsi 1 (Disarankan — 100% identik dengan data realistis staging)**:
  ```bash
  mysql -u <user> -p <nama_db> < bapperida_production_dump.sql
  ./target/release/web-bapperida-rust migrate
  ```
- **Opsi 2 (Inisialisasi baru dengan auto-seeder resmi)**:
  ```bash
  ./target/release/web-bapperida-rust migrate
  ```

### D. Salin Folder Upload & Atur Permission
```bash
mkdir -p /var/www/web-bapperida-rust/public/uploads /var/www/web-bapperida-rust/storage
chown -R www-data:www-data /var/www/web-bapperida-rust/public/uploads /var/www/web-bapperida-rust/storage
chmod -R 755 /var/www/web-bapperida-rust/public/uploads
```

### E. Aktifkan Systemd Service & Nginx
```bash
sudo cp deploy/bapperida-portal.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now bapperida-portal
sudo systemctl status bapperida-portal

sudo cp deploy/nginx-bapperida.conf /etc/nginx/sites-available/bapperida.conf
sudo ln -s /etc/nginx/sites-available/bapperida.conf /etc/nginx/sites-enabled/
sudo nginx -t && sudo systemctl reload nginx
```

---

## 3. Ringkasan Fitur Keamanan untuk Audit Diskominfo / CSIRT
1. **Security Headers Otomatis**: `Content-Security-Policy` (ketat di production), `Strict-Transport-Security` (HSTS 1 tahun + preload), `X-Frame-Options: SAMEORIGIN`, `X-Content-Type-Options: nosniff`, `Referrer-Policy`, `Permissions-Policy`, `Cross-Origin-Opener-Policy`.
2. **Otentikasi Hardened**: Jalur login di `/auth/signin`, CAPTCHA kriptografis server-side (single-use + TTL), anti-bot honeypot, rate limiting (`Throttle`), account lockout otomatis, dan session regeneration.
3. **RBAC Defense-in-Depth**: Middleware `require_super_admin` menolak bypass URL antar-role (HTTP 403) dan mencatat otomatis ke `activity_logs` (`security.unauthorized_access`).
4. **Anti-SQLi, Anti-XSS, Anti-CSRF & Upload Magic Bytes**: Seluruh query menggunakan ORM berparameter, sanitasi HTML/XSS terpusat di `src/services/security.rs`, proteksi CSRF bawaan, dan verifikasi magic bytes asli pada setiap unggahan file/foto.
5. **Audit Trail ISO & SEO**: Halaman `/admin/audit-trail` dengan filter, paginasi, & Export Excel 2 sheet, serta `/sitemap.xml`, `/robots.txt`, dan JSON-LD `GovernmentOrganization` dinamis.

---

## 4. Checklist Wajib Sebelum Go-Live
- [ ] Ganti kata sandi default akun Super Admin melalui `/admin/pengaturan-akun`.
- [ ] Pastikan `APP_ENV=production` dan `APP_DEBUG=false`.
- [ ] Verifikasi HTTPS, `/sitemap.xml`, `/robots.txt`, dan `/auth/signin` merespons HTTP 200.
- [ ] Periksa security headers melalui `curl -I https://bapperida.pringsewukab.go.id/`.
