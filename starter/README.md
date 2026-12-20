# Starter inertia-panel

Aplikasi Laravel Rust kecil dengan panel admin dari inertia-panel. Salin folder ini untuk proyek baru.

Isinya panel `/admin` dengan login, resource Pengguna, Dasbor dengan "Perlu dilihat", dan tes. Databasenya SQLite.

Langkah lengkapnya ada di [docs/mulai-proyek-baru.md](../docs/mulai-proyek-baru.md).

Ringkasnya:

```bash
cp .env.example .env
npm install && npm run build
cargo run -- key:generate
cargo run -- migrate
cargo run -- db:seed
cargo run
```

Lalu buka http://localhost:8000/admin dan masuk dengan `admin@contoh.test` / `password`.
