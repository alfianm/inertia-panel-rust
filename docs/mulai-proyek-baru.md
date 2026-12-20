# Mulai proyek baru dengan inertia-panel

`starter/` adalah aplikasi Laravel Rust kecil yang sudah memakai panel. Isinya:

- panel `/admin` dengan login, berbahasa Indonesia;
- resource Pengguna lengkap: tabel, form, detail, dan pesan validasi;
- Dasbor dengan satu angka dan kartu "Perlu dilihat";
- tes integrasi.

Database-nya SQLite, jadi tidak perlu menjalankan server database.

Paket `inertia-panel` (crate dan npm) **belum dipublikasikan** ke crates.io maupun npm. Karena itu proyek baru memakainya lewat path lokal ke clone repo `inertia-panel-rust` (crate) dan `inertia-panel` (paket React). Langkah 3 di bawah mengatur path itu.

Kebutuhan: Rust 1.99+, Node 22+, dan clone kedua repo itu di komputer Anda. Contoh di bawah menganggap keduanya ada di `~/Projects`, dan proyek baru dibuat di `~/Projects/nama-proyek`:

```bash
cd ~/Projects
git clone https://github.com/alfianm/inertia-panel-rust.git
git clone https://github.com/alfianm/inertia-panel.git
```

## 1. Salin starter

```bash
cp -R ~/Projects/inertia-panel-rust/starter ~/Projects/nama-proyek
cd ~/Projects/nama-proyek
rm -rf target node_modules public/build .env
```

Baris `rm` hanya membersihkan hasil build kalau starter pernah dijalankan.

## 2. Ganti nama paket

Di `Cargo.toml`, ganti `name = "inertia-panel-starter"` dengan nama proyek Anda. Jangan ubah bagian `[lib] name = "app"`, karena tes dan `main.rs` memakai nama itu.

Nama yang tampil di panel diambil dari `APP_NAME` di `.env` (langkah 4).

## 3. Arahkan dependensi ke clone inertia-panel

Starter menunjuk ke `../rust`, `../laravel-rust`, dan `../../inertia-panel/react`. Setelah disalin ke tempat lain, path itu harus diganti ke lokasi clone `inertia-panel-rust` dan `inertia-panel`. Pakai path absolut supaya tidak salah hitung `../`.

`Cargo.toml`:

```toml
inertia-panel = { path = "/Users/nama-anda/Projects/inertia-panel-rust/rust" }
inertia-panel-laravel = { path = "/Users/nama-anda/Projects/inertia-panel-rust/laravel-rust" }
```

Paket React dipasang dari file `.tgz` yang dibuat di folder `react` repo `inertia-panel`:

```bash
cd ~/Projects/inertia-panel/react
npm install
npm run build
npm pack

cd ~/Projects/nama-proyek
npm install ~/Projects/inertia-panel/react/inertia-panel-0.1.0.tgz
```

Perintah terakhir menulis path itu ke `package.json` dan `package-lock.json`.

Kalau paket React diperbarui, jalankan lagi `npm run build && npm pack` di folder `react`. Setelah itu ulangi perintah `npm install ~/Projects/inertia-panel/react/inertia-panel-0.1.0.tgz` di proyek Anda, lengkap dengan path file-nya.

`npm install` tanpa path tidak cukup. Nama file `.tgz` tetap sama, jadi npm memakai salinan lama dari cache.

## 4. Buat `.env`, siapkan database, jalankan

```bash
cd ~/Projects/nama-proyek
cp .env.example .env
npm install            # dependensi lain; inertia-panel sudah terpasang di langkah 3
npm run build
cargo run -- key:generate
cargo run -- migrate
cargo run -- db:seed
cargo run
```

Kalau sudah memasang CLI `laravel`, `cargo run -- <perintah>` bisa ditulis `laravel <perintah>`.

Setelah server berjalan:

1. Buka http://localhost:8000/admin.
2. Masuk dengan `admin@contoh.test` / `password`.
3. Dasbor menampilkan "Perlu dilihat" dengan chip "2 belum diverifikasi", yaitu dua akun contoh yang emailnya belum diverifikasi.

Saat mengembangkan, `npm run dev` menjalankan server Rust, antrean, dan Vite sekaligus, dan memuat ulang otomatis.

Port lain: `cargo run -- serve --port 8010`.

Tes: `cargo test`. Tes memakai SQLite di memori, jadi tidak menyentuh database di `.env`.

**Pindah ke PostgreSQL:**

1. Di `Cargo.toml`, ganti fitur `database-sqlite` menjadi `database-postgres`.
2. Di `.env`, ganti `DB_CONNECTION` dan `DATABASE_URL` seperti contoh di `.env.example`.
3. Di `src/config/database.rs`, ganti koneksi bawaan `sqlite` menjadi `postgres`.

## 5. Tambah resource pertama

Satu tabel database menjadi satu resource: satu `impl PanelResource`. Contohnya ada di `src/admin/users.rs`, dan semua pilihannya dijelaskan di [laravel-rust.md](laravel-rust.md).

1. **Model dan migrasi.** Buat migrasi di `database/migrations/` dan model di `src/models/`. Lihat `user.rs` untuk polanya.
2. **Resource.** Buat `src/admin/produk.rs` berisi `pub struct ProdukResource;` dan `impl PanelResource for ProdukResource`:
   - `SLUG`, `LABEL`, `PLURAL_LABEL`;
   - `query()`, `table()`, `form()`, `infolist()`, `title()`, `create()`, `update()`;
   - tipe input `Store` dan `Update` dengan pesan validasi.
3. **Daftarkan** resource itu di `src/admin/mod.rs`:

   ```rust
   pub mod produk;

   fn resources(resources: &mut Resources<Self>) {
       resources.add::<UserResource>().add::<produk::ProdukResource>();
   }
   ```

   Route, halaman, link navigasi, dan izin akses ikut dibuat.
4. **"Perlu dilihat"** (opsional). Tandai opsi filter yang perlu ditindak:

   ```rust
   Filter::select("stok")
       .label("Stok")
       .options([("menipis", "Stok 5 atau kurang"), ("habis", "Habis")])
       .attention("menipis", Color::Warning)
       .attention("habis", Color::Danger)
   ```

   Lalu tangani setiap nilai itu di `fn filter`. Kalau tidak ditangani, filter tidak menyaring apa pun, dan chip menghitung **semua** baris.

   Chip tampil di atas tabel dan di kartu "Perlu dilihat" Dasbor. Untuk menandai baris yang dihitung chip dengan garis warna, isi `fn tone`.

## 6. Ganti aksen dan tampilan

- **Aksen.** Warna tombol, link, dan menu aktif diatur di `src/admin/mod.rs`: `.primary_color("#2c5cc5")`. Panel menyesuaikan kontrasnya sendiri untuk mode terang dan gelap.
- **Token lain.** Ganti di `resources/css/app.css`:

  ```css
  .ip-root {
      --ip-font: 'Inter', sans-serif; /* bawaan: Figtree, ikut di paket */
      --ip-radius-card: 8px;          /* bawaan 12px */
      --ip-radius-control: 6px;       /* bawaan 8px */
      --ip-row-y: 8px;                /* jarak atas-bawah baris tabel, bawaan 12px */
  }
  ```

  Daftar lengkap token ada di [contract.md](https://github.com/alfianm/inertia-panel/blob/main/docs/contract.md#tema).
- **Font sendiri.** Kalau `--ip-font` diganti, muat font itu di aplikasi Anda, misalnya lewat `@font-face` di `app.css`. Figtree ikut di dalam paket, jadi tema bawaan tidak butuh CDN.
