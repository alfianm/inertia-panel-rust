# inertia-panel-rust

Crate Rust untuk [inertia-panel](https://github.com/alfianm/inertia-panel), panel admin ala Filament untuk Laravel Rust. Halaman React-nya ada di repo inertia-panel, dan versi Go-nya di [inertia-panel-go](https://github.com/alfianm/inertia-panel-go).

| Folder | Isi |
|---|---|
| `rust/` | crate `inertia-panel`: builder tipe-aman untuk props (serde) |
| `laravel-rust/` | crate `inertia-panel-laravel`: trait `Panel` dan `PanelResource`, service provider, handler CRUD, login, dashboard, izin |
| `starter/` | aplikasi Laravel Rust awal untuk proyek baru |
| `contract/` | skema dan fixture JSON acuan yang ditulis dari crate `inertia-panel`; salinannya ada di repo inertia-panel dan inertia-panel-go |
| `docs/` | [laravel-rust.md](docs/laravel-rust.md) · [mulai-proyek-baru.md](docs/mulai-proyek-baru.md) |

Clone repo ini berdampingan dengan [inertia-panel](https://github.com/alfianm/inertia-panel), karena starter memasang paket React dari `../../inertia-panel/react`.

## Perintah

```bash
cd rust && cargo test
cargo run --example users -- --write ../contract/fixtures   # tulis ulang fixture setelah kontrak berubah
cd ../laravel-rust && cargo test
```

Setelah kontrak berubah, jalankan `contract/update.sh` di repo inertia-panel. Skrip itu menyalin kontrak ke React dan Go, lalu mengecek keduanya.
