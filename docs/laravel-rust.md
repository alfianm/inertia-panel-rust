# Memasang di Laravel Rust

Panduan ini sudah dicoba di aplikasi Laravel Rust sungguhan: `laravel-rust` 0.1.4, Rust 1.100, Postgres, Inertia v3, React 19. Panel di bawah (login, dashboard, resource Users dan Produk, pencarian kategori, upload foto) lulus 36 tes fitur (`cargo test`). Semua alurnya juga diklik di Chrome: login, dashboard, cari, filter, urutkan, paginasi, pilih kategori dengan mengetik, unggah lalu ganti dan hapus foto, buat (dengan error validasi), lihat, ubah, hapus, hapus banyak sekaligus, dan keluar, di layar lebar maupun 390px.

Panel ditulis sebagai satu `impl Panel`: siapa yang boleh masuk, daftar resource-nya, dan isi dashboard. Satu resource ditulis sebagai satu `impl PanelResource`: kolom tabel, field form, isi halaman detail, cara membuat serta mengubah record, dan siapa boleh melakukan apa. Route, handler, halaman login, dashboard, navigasi, tombol, breadcrumb, toast, dialog hapus, dan pemeriksaan izin dibuat oleh crate `inertia-panel-laravel`.

## 1. Pasang crate

```toml
# Cargo.toml aplikasi kamu
[dependencies]
inertia-panel = { path = "../inertia-panel-rust/rust" }                 # skema: tabel, form, infolist, widget
inertia-panel-laravel = { path = "../inertia-panel-rust/laravel-rust" } # panel, resource, route, handler
laravel-rust = { version = "0.1", features = ["database-postgres"] }
serde_json = "1"
```

`inertia-panel` hanya membangun JSON dan tidak bergantung pada framework web. `inertia-panel-laravel` memakai `laravel-rust` dengan fitur `database` dan `inertia`, sedangkan driver database (`database-postgres`, `database-mysql`, atau `database-sqlite`) tetap dipilih aplikasi.

## 2. Pasang halaman React

Build paket React, bungkus jadi tarball, lalu pasang tarball itu di aplikasi:

```bash
cd ../inertia-panel/react && npm install && npm run build && npm pack
cd -   # kembali ke aplikasi
npm install ../inertia-panel/react/inertia-panel-0.1.0.tgz
```

Pakai tarball, bukan `npm install ../inertia-panel/react`. Instalasi dari folder membuat symlink, lalu Vite bisa memuat React dua kali (satu dari aplikasi, satu dari `node_modules` paket) dan hook React gagal. Dengan tarball, `npm ls react` menunjukkan satu versi saja (`deduped`). Setiap kali paket React berubah, ulangi `npm run build && npm pack` lalu `npm install` tarball-nya lagi.

Aplikasi Laravel Rust baru **tidak punya fungsi `resolve`**. Halamannya dicari otomatis oleh plugin `@inertiajs/vite`, tapi hanya selama `createInertiaApp` tidak punya `resolve`. Begitu kamu menambahkan `resolve`, pencarian otomatis itu mati, jadi `./pages` harus di-glob sendiri:

```tsx
// resources/js/app.tsx
import '../css/app.css';
import 'inertia-panel/style.css';
import { createInertiaApp, router, type ResolvedComponent } from '@inertiajs/react';
import { resolvePanelPage } from 'inertia-panel';

void createInertiaApp({
    serverHead: true,
    // An explicit resolve turns off the @inertiajs/vite page resolver, so ./pages is globbed here.
    resolve: async (name) => {
        const panelPage = resolvePanelPage(name);
        if (panelPage) {
            return panelPage;
        }

        const pages = import.meta.glob<{ default: ResolvedComponent }>('./pages/**/*.tsx');
        const page = pages[`./pages/${name}.tsx`];
        if (!page) {
            throw new Error(`Page not found: ${name}`);
        }

        return (await page()).default;
    },
    progress: {
        color: '#F53003',
    },
});
```

Bagian lain dari `app.tsx` bawaan (misalnya listener `laravel:restarted`) biarkan seperti semula.

CSS paket sudah jadi (Tailwind v4 tanpa Preflight, semua gaya dibatasi di `.ip-root`), jadi tidak perlu mengubah konfigurasi Tailwind. Panel memakai font sistem dan warna abu netral, jadi satu-satunya warna yang bukan status adalah aksen aplikasi: atur dengan `.primary_color("#1f3f73")` di `layout()`. Panel menggelapkan atau mencerahkan aksen itu sendiri supaya teks di atasnya dan teks berwarna aksen tetap terbaca di mode terang dan gelap.

## 3. Panel dan service provider

Panel hanya bisa dibuka oleh user yang sudah login, dan login ke panel hanya untuk user yang diizinkan `can_access`. Di aplikasi contoh, izin itu adalah kolom `is_admin` di tabel `users`:

```rust
// database/migrations/2026_12_06_233030_add_is_admin_to_users_table.rs
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.boolean("is_admin").default(false);
        })
        .await
}
```

Di model `User`, tambahkan `#[default] pub is_admin: bool`. `#[default]` memberi tahu `create!` bahwa kolom ini punya nilai bawaan di database. Factory bisa diberi state `admin()` untuk tes.

```rust
// src/admin/mod.rs
use inertia_panel::prelude::*;
use inertia_panel_laravel::Resources;
use laravel::auth::Access;

pub mod products;
pub mod users;

use crate::models::User;
use products::ProductResource;
use users::UserResource;

/// The admin panel at `/admin`: only users marked as admins sign in to it.
pub struct Admin;

impl inertia_panel_laravel::Panel for Admin {
    type User = User;

    const PATH: &'static str = "/admin";
    const LOCALE: &'static str = "id";

    async fn can_access(user: &User) -> laravel::Result<Access> {
        Ok(user.is_admin.into())
    }

    /// The pages and the navigation, in this order.
    fn resources(resources: &mut Resources<Self>) {
        resources.add::<ProductResource>().add::<UserResource>();
    }

    fn layout(panel: Panel) -> Panel {
        panel
            .brand(format!("{} Admin", laravel::config().app.name))
            // The indigo of the shop's own accent, from tenun dye.
            .primary_color("#1f3f73")
            .dark_mode()
            .user_menu_item(MenuItem::new("Lihat toko", "/").icon("home"))
    }
}
```

Lalu daftarkan service provider-nya di `src/app.rs`. Hanya itu yang perlu dilakukan di sisi route:

```rust
// src/app.rs
use inertia_panel_laravel::PanelProvider;

use crate::admin::Admin;

Application::configure()
    .with_providers(|providers| {
        providers.add(PanelProvider::<Admin>::new());
    })
    // ...with_auth, with_routing, with_middleware seperti biasa
```

Provider mendaftarkan semua route panel di grup `web`, di bawah `PATH`:

| Route | Isinya |
|---|---|
| `GET /admin/login`, `POST /admin/login` | Halaman dan form login. User yang sudah login dan boleh masuk langsung dibawa ke dashboard |
| `POST /admin/logout` | Keluar, lalu kembali ke halaman login |
| `GET /admin` | Dashboard (bagian 6) |
| `/admin/{slug}/...` | Halaman setiap resource di `resources()` (bagian 4) |

Yang perlu diketahui:

- **`can_access` wajib ditulis.** Tidak ada nilai bawaan, supaya panel baru tidak pernah terbuka untuk semua akun. Fungsi ini dicek saat login dan di setiap halaman.
- **Tamu dikirim ke halaman login panel**, lalu setelah login kembali ke halaman yang tadi ia buka, atau ke dashboard. Panel tidak memakai `#[laravel::auth::page(login)]`, jadi halaman login aplikasi (misalnya untuk pelanggan) tetap terpisah. Request yang meminta JSON mendapat 401.
- **Form login** mengecek email dan password, lalu `can_access`, dan dibatasi 5 kali gagal per menit untuk tiap email dan IP. Keluar menghapus sesi dan riwayat browser panel.
- **Halaman panel dienkripsi di riwayat browser.** Setelah keluar, tombol back tidak bisa menampilkan isinya lagi. Fitur ini butuh HTTPS atau `localhost`.
- **Layout ikut dikirim di setiap halaman panel** sebagai props `panel` (brand, bahasa, navigasi, menu user) dan `auth.user` (`id`, `name`, `email`, `avatar` saja; hash password dan kolom lain tidak pernah dikirim). Middleware Inertia aplikasi tidak perlu membagikannya lagi.
- **`layout()` mengubah tampilan bersama.** Ia menerima panel yang sudah berisi nama aplikasi sebagai brand, bahasa `LOCALE`, dan navigasi. Menu **Keluar** ditambahkan setelahnya, jadi selalu ada di urutan terakhir.

Buat akun admin pertama dengan seeder:

```rust
// database/seeders/mod.rs
#[seeder]
pub async fn admin() -> laravel::Result<()> {
    create!(User {
        name: "Admin Toko",
        email: "admin@toko.test",
        password: "password",
        email_verified_at: laravel::now(),
        is_admin: true,
    })
    .await?;

    Ok(())
}
```

```bash
laravel migrate && laravel db:seed admin
```

## 4. Resource pertama: Users

Versi ini memakai tabel `users` bawaan Laravel Rust, ditambah kolom `is_admin` tadi:

```rust
// src/admin/users.rs
use inertia_panel::prelude::*;
use inertia_panel_laravel::PanelResource;
use laravel::auth::Access;
use laravel::db::Builder;
use laravel::hash::Password;
use laravel::model::{create, update};
use laravel::validation::invalid;
use serde_json::{Value, json};

use super::Admin;
use crate::models::User;

pub struct UserResource;

impl PanelResource for UserResource {
    type Panel = Admin;
    type Model = User;
    type Store = StoreUser;
    type Update = UpdateUser;

    const SLUG: &'static str = "users";
    const LABEL: &'static str = "Pengguna";
    const PLURAL_LABEL: &'static str = "Pengguna";
    const SEARCH: &'static [&'static str] = &["name", "email"];
    const ICON: Option<&'static str> = Some("users");
    const GROUP: Option<&'static str> = Some("Akses");

    fn query() -> Builder<User> {
        User::query()
    }

    fn default_query() -> inertia_panel::Query {
        inertia_panel::Query::new().sort("created_at", Direction::Desc).per_page(10)
    }

    async fn table() -> laravel::Result<Table> {
        Ok(Table::new()
            .heading("Semua pengguna")
            .searchable("Cari nama atau email")
            .column(Column::text("name").label("Pengguna").description("email").avatar().sortable())
            .column(Column::boolean("verified").label("Email terverifikasi"))
            .column(Column::boolean("is_admin").label("Admin"))
            .column(Column::text("created_at").label("Bergabung").format(Format::date()).sortable().toggleable())
            .filter(Filter::select("verified").label("Email").options([("ya", "Terverifikasi"), ("tidak", "Belum")]))
            .per_page_options([10, 25, 50])
            .empty_state("Tidak ada pengguna yang cocok", "Coba nama lain, atau hapus filternya."))
    }

    fn filter(query: Builder<User>, name: &str, value: &str) -> Builder<User> {
        match (name, value) {
            ("verified", "ya") => query.filter(User::email_verified_at.is_not_null()),
            ("verified", "tidak") => query.filter(User::email_verified_at.is_null()),
            _ => query,
        }
    }

    async fn form(op: Operation) -> laravel::Result<Form> {
        let password = match op {
            Operation::Create => Field::password("password").required().helper_text("Minimal 8 karakter"),
            Operation::Edit => Field::password("password").label("Password baru").helper_text("Kosongkan kalau tidak diganti"),
        };

        Ok(Form::new().section(
            Section::new().heading("Akun").description("Nama dan cara masuk").columns(2).fields([
                Field::text("name").label("Nama").required(),
                Field::email("email").required(),
                password,
                Field::toggle("is_admin").label("Akses admin").helper_text("Bisa masuk ke panel ini"),
            ]),
        ))
    }

    fn infolist() -> Infolist {
        Infolist::new()
            .columns(3)
            .section(InfoSection::new().columns(1).span(Span::Cols(1)).align(Align::Center).entries([
                Entry::avatar("name"),
                Entry::text("name").hidden_label().large(),
            ]))
            .section(InfoSection::new().heading("Detail").columns(2).span(Span::Cols(2)).entries([
                Entry::text("email"),
                Entry::boolean("verified").label("Status email").bool_labels("Terverifikasi", "Belum diverifikasi"),
                Entry::boolean("is_admin").label("Akses admin").bool_labels("Bisa masuk panel", "Tidak"),
                Entry::text("created_at").label("Bergabung").format(Format::date().style(DateStyle::Long)),
                Entry::text("updated_at").label("Terakhir diubah").format(Format::datetime()),
            ]))
    }

    /// Never the password hash: the record goes to the browser.
    fn record(user: &User) -> Value {
        json!({
            "id": user.id,
            "name": user.name,
            "email": user.email,
            "verified": user.email_verified_at.is_some(),
            "is_admin": user.is_admin,
            "created_at": user.created_at,
            "updated_at": user.updated_at,
        })
    }

    fn title(user: &User) -> String {
        user.name.clone()
    }

    fn subtitle(user: &User) -> Option<String> {
        Some(user.email.clone())
    }

    async fn create(_admin: &User, input: StoreUser) -> laravel::Result<User> {
        // `create!` hashes the password because the column is a `PasswordHash`.
        create!(User {
            name: &input.name,
            email: &input.email,
            password: &input.password,
            is_admin: input.is_admin,
        })
        .await
    }

    async fn update(admin: &User, mut user: User, input: UpdateUser) -> laravel::Result<User> {
        // Turning it off would lock them out of the panel they're using.
        if admin.id == user.id && !input.is_admin {
            invalid!(is_admin => "Kamu tidak bisa mencabut akses adminmu sendiri.");
        }

        update!(user { name: &input.name, email: &input.email, is_admin: input.is_admin }).await?;

        if let Some(password) = &input.password {
            update!(user { password }).await?;
        }

        Ok(user)
    }

    fn delete_warning() -> Option<&'static str> {
        Some("Pengguna yang dihapus tidak bisa masuk lagi.")
    }

    async fn can_delete(admin: &User, user: &User) -> laravel::Result<Access> {
        Ok(if admin.id == user.id {
            Access::deny("Kamu tidak bisa menghapus akunmu sendiri.")
        } else {
            Access::allow()
        })
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreUser {
    // Laravel Rust's own messages are English, so each rule says its message in the panel's language.
    #[validate(required.message("Nama wajib diisi."), max_length(255).message("Nama paling panjang 255 karakter."))]
    pub name: String,
    #[validate(
        required.message("Email wajib diisi."),
        email.message("Tulis alamat email yang benar, misalnya nama@contoh.com."),
        max_length(255).message("Email paling panjang 255 karakter."),
        unique(User::email).message("Email ini sudah dipakai akun lain.")
    )]
    pub email: String,
    #[validate(required.message("Password wajib diisi."), password.message("Password minimal 8 karakter."))]
    pub password: Password,
    #[serde(default)]
    pub is_admin: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUser {
    // The same messages as StoreUser; only the email's own record is left out of `unique`.
    #[validate(required.message("Nama wajib diisi."), max_length(255).message("Nama paling panjang 255 karakter."))]
    pub name: String,
    #[validate(
        required.message("Email wajib diisi."),
        email.message("Tulis alamat email yang benar, misalnya nama@contoh.com."),
        max_length(255).message("Email paling panjang 255 karakter."),
        unique(User::email, ignore = route("user")).message("Email ini sudah dipakai akun lain.")
    )]
    pub email: String,
    /// An empty field arrives as `None`, so the old password stays.
    #[validate(password.message("Password minimal 8 karakter."))]
    pub password: Option<Password>,
    #[serde(default)]
    pub is_admin: bool,
}
```

Yang dibuat crate untukmu:

| Bagian | Isinya |
|---|---|
| Route | `GET /users`, `GET /users/create`, `POST /users`, `POST /users/actions`, `GET /users/options`, `GET /users/{user:id}`, `GET /users/{user:id}/edit`, `PUT /users/{user:id}`, `DELETE /users/{user:id}` |
| Navigasi | Link **Pengguna** dengan ikon `ICON` di grup `GROUP`, aktif di semua halaman resource itu (bagian 5) |
| Tabel | Nama record menjadi link ke halaman detail, jadi baris hanya membawa action **Ubah**; **Lihat** tidak diulang sebagai tombol. Bulk action **Hapus terpilih** dengan dialog konfirmasi. Setiap baris membawa `_title` dari `title()`, sehingga pembaca layar menyebut "Ubah Rina", bukan isi kolom pertama |
| Pencarian dan urutan | Kata kunci dicari di setiap kolom `SEARCH` (cukup cocok di salah satunya). Kolom `.sortable()` yang memang ada di model boleh dipakai untuk mengurutkan, dan nilai lain dari URL diabaikan |
| Form | Tujuan submit, tombol **Buat pengguna** / **Simpan perubahan** / **Batal**. Form buat dimulai kosong: angka `null`, toggle `false`, tags `[]`, file `null`. Form ubah hanya diisi field-nya sendiri dari `record()`, dan password selalu kosong |
| Halaman detail | Judul dari `title()`, breadcrumb, tombol **Ubah** dan **Hapus** |
| Simpan, ubah, hapus | Redirect ke halaman yang tepat dengan toast **Pengguna dibuat**, **Perubahan disimpan**, atau **Pengguna dihapus** |
| Hapus record yang masih dipakai | Kalau foreign key menolak penghapusan, admin mendapat toast merah dan tidak ada yang terhapus, juga untuk hapus banyak |
| Izin | Setiap halaman dan endpoint mengecek login, `can_access`, lalu izin resource-nya. Tombol yang tidak diizinkan disembunyikan. Lihat bagian 7 |

Hal yang perlu diperhatikan:

- **Validasi tetap ditulis sendiri.** `Store` dan `Update` adalah input `#[laravel::input]` biasa, jadi semua aturan Laravel Rust tersedia. Gagal validasi berarti redirect balik dengan `errors`, dan form menampilkan error per field (kunci = nama field).
- **Pesan validasi ditulis per aturan.** Pesan bawaan Laravel Rust berbahasa Inggris dan memakai nama kolom (`The name field is required.`), dan belum ada file terjemahan seperti `lang/id`. Tulis pesannya dengan `.message("…")` pada setiap aturan. Field angka atau pilihan (`i64`, `i32`) yang dikosongkan gagal di aturan `required` yang tersirat dari tipenya, jadi beri juga `required.message("Harga wajib diisi.")`; isian yang bukan angka memakai `invalid = "Isi harga dengan angka."`. Form login panel sudah memakai bahasa `LOCALE`.
- **`widgets()` hanya untuk angka yang tidak terlihat di tabel.** Kartu statistik di atas tabel mengulang isinya kalau hanya menghitung baris. Contoh di atas tidak memakainya; angka toko ada di dashboard (bagian 6).
- **`create` dan `update` menerima user yang sedang login** sebagai argumen pertama. Pakai untuk aturan yang bergantung pada isian dan pada siapa yang mengisi, seperti larangan mencabut akses admin sendiri di atas. `invalid!` di sana tampil sebagai error di bawah field-nya, sama seperti error validasi.
- **Nama parameter route** untuk `ignore = route("user")` adalah nama parameter model (`RouteModel::PARAMETER`, biasanya nama model dalam huruf kecil).
- **`record()` adalah semua yang dilihat browser.** Bawaannya `serde_json::to_value(model)`. Tulis sendiri kalau model punya kolom rahasia seperti hash password, atau kalau perlu nilai turunan seperti `verified`.
- **Setiap input butuh aturan otorisasi.** `#[validate(authenticated)]` sudah cukup: izin panel dan resource dicek crate sebelum input divalidasi, jadi user yang tidak berhak tidak pernah melihat error validasi.
- **Nama `Query` bentrok** antara `inertia_panel::prelude` dan `laravel::prelude`. Di file resource cukup impor `inertia_panel::prelude::*` dan tulis `inertia_panel::Query` lengkap.

## 5. Navigasi

Sidebar dibuat dari `resources()`, jadi resource baru cukup ditambahkan di satu tempat:

- **Dasbor** selalu paling atas.
- Resource tanpa `GROUP` menyusul di bawah Dasbor. Resource dengan `GROUP` dikumpulkan di bawah judul grup itu, dengan urutan grup sesuai kemunculan pertamanya di `resources()`.
- Link memakai `PLURAL_LABEL` dan `ICON`, dan aktif di semua halaman resource itu (daftar, buat, detail, ubah).
- **Resource yang daftarnya tidak boleh dibuka user (`can_view_any` ditolak) tidak muncul di sidebar.**

Di aplikasi contoh hasilnya: **Dasbor**, lalu grup **Toko** berisi **Produk**, lalu grup **Akses** berisi **Pengguna**.

URL setiap halaman diambil dari route yang terdaftar, jadi kalau `PATH` diganti menjadi `/panel`, link, redirect, dan sidebar ikut berubah. Untuk link buatan sendiri tersedia `url::<UserResource>()` (daftar), `dashboard_url::<Admin>()`, `login_url::<Admin>()`, `logout_url::<Admin>()`, dan `nav_item::<UserResource>(path)`.

## 6. Dashboard

`GET /admin` menampilkan judul halaman lalu `widgets()` dari `Panel`. Ada empat jenis widget:

| Widget | Isinya |
|---|---|
| `Widget::stat(label, value)` | Kartu angka, sama dengan widget di atas tabel. Bisa diberi `.format(..)`, `.color(..)`, `.icon(..)`, `.description(..)` |
| `ChartWidget::bar(judul, label)` / `ChartWidget::line(judul, label)` | Grafik batang atau garis dengan satu atau beberapa `Dataset`. Nilainya ikut `.format(..)` di tooltip, dan angkanya juga tersedia sebagai tabel untuk pembaca layar |
| `DashboardWidget::attention(judul)` | Kartu "Perlu dilihat". Panel mengisinya sendiri dari opsi filter yang ditandai `.attention(..)` di semua resource yang boleh dibuka user (lihat bagian 8). Tanpa item, kartunya bertuliskan "Semua aman". Kalau user tidak boleh membuka satu pun resource yang menandai opsi, kartunya tidak dikirim. Kartu yang sudah diisi aplikasi lewat `AttentionWidget::new(judul).items(..)` dibiarkan apa adanya |
| `TableWidget::new(judul)` | Daftar pendek tanpa paginasi, misalnya lima pesanan terbaru. Kolomnya sama dengan kolom tabel resource; `.record_url("/x/{id}")` membuat kolom teks pertama menjadi link, `.action(..)` menambah tombol di samping judul |

Kartu statistik dan kartu "Perlu dilihat" yang berurutan membentuk satu baris. Grafik dan tabel tersusun dua kolom di layar lebar; `.span(Span::Full)` membuatnya selebar halaman.

```rust
// src/admin/mod.rs, di dalam impl Panel for Admin
async fn widgets(_admin: &User) -> laravel::Result<Vec<DashboardWidget>> {
    let now = laravel::now();
    let since = now.minus(14.days()).timestamp();
    let before = now.minus(28.days()).timestamp();
    let revenue: i64 = Order::query().filter(Order::created_at.ge(since)).sum("total").await?.unwrap_or(0);
    let revenue_before: i64 = Order::query()
        .filter(Order::created_at.ge(before))
        .filter(Order::created_at.lt(since))
        .sum("total")
        .await?
        .unwrap_or(0);

    // A number says what it compares to. What needs doing comes from the resources' filters.
    Ok(vec![
        Widget::stat("Pendapatan 14 hari", revenue)
            .format(Format::money("IDR").decimals(0))
            .icon("receipt")
            .description(format!("14 hari sebelumnya: {}", rupiah(revenue_before)))
            .into(),
        DashboardWidget::attention("Perlu dilihat"),
        orders_per_day(14).await?.into(),
        latest_orders().await?.into(),
    ])
}
```

`rupiah` di sini fungsi kecil milik aplikasi yang menulis `Rp 1.250.000`; deskripsi kartu adalah teks biasa, jadi angkanya diformat sendiri.

```rust
/// Orders per day over the last `days` days, today included, by UTC date.
async fn orders_per_day(days: i64) -> laravel::Result<ChartWidget> {
    let now = laravel::now();
    let dates: Vec<_> = (0..days).rev().map(|ago| now.minus(ago.days())).collect();
    let keys: Vec<String> = dates.iter().map(|date| date.format("%Y-%m-%d")).collect();
    let recent = Order::query().filter(Order::created_at.ge(now.minus(days.days()).timestamp())).get().await?;

    let mut counts = vec![0_i64; dates.len()];
    for order in &recent {
        let day = order.created_at.format("%Y-%m-%d");
        if let Some(index) = keys.iter().position(|key| *key == day) {
            counts[index] += 1;
        }
    }

    Ok(ChartWidget::bar("Pesanan per hari", dates.iter().map(|date| date.format("%-d/%-m")))
        .description(format!("{days} hari terakhir"))
        .dataset(Dataset::new("Pesanan", counts).color(Color::Primary)))
}

async fn latest_orders() -> laravel::Result<TableWidget> {
    let orders = Order::query().order_by(Order::created_at.desc()).limit(5).get().await?;

    Ok(TableWidget::new("Pesanan terbaru")
        .column(Column::text("code").label("Kode"))
        .column(Column::text("customer_name").label("Pembeli").description("city"))
        .column(Column::text("total").format(Format::money("IDR").decimals(0)).align(Align::End))
        .column(Column::text("created_at").label("Waktu").format(Format::datetime()))
        .rows(orders.iter().map(|order| json!({
            "id": order.code,
            "code": order.code,
            "customer_name": order.customer_name,
            "city": order.city,
            "total": order.total,
            "created_at": order.created_at,
        })))
        .record_url("/pesanan/{id}")
        .empty_text("Belum ada pesanan.")
        .span(Span::Full))
}
```

- `widgets()` menerima user yang login, jadi isinya bisa berbeda per orang.
- Setiap baris `TableWidget` butuh `id`; itulah yang mengisi `{id}` di `record_url`.
- Tanpa `widgets()`, dashboard hanya berisi judulnya.
- Kartu statistik tidak berwarna kecuali diberi `.color(..)`. Yang perlu ditindak sebaiknya masuk kartu "Perlu dilihat", bukan diwarnai di kartu angka.
- Kartu "Perlu dilihat" menjalankan satu `COUNT` per opsi yang ditandai di setiap resource, setiap kali Dasbor dibuka. `can_view_any` setiap resource ditanya sekali per halaman, untuk navigasi dan kartu sekaligus.

## 7. Izin per resource

Setelah `can_access`, setiap aksi mengecek izin resource-nya. Semuanya mengizinkan kalau tidak ditulis:

| Method | Dicek di | Kalau ditolak |
|---|---|---|
| `can_view_any(user)` | Daftar | Link di sidebar disembunyikan; daftar menjawab 403 |
| `can_view(user, record)` | Halaman detail | Nama record di baris itu tidak menjadi link; halaman menjawab 403 |
| `can_create(user)` | Form buat dan simpan | Tombol **… baru** disembunyikan |
| `can_update(user, record)` | Form ubah dan simpan | Action **Ubah** di baris itu dan tombol **Ubah** di halaman detail disembunyikan |
| `can_delete(user, record)` | Hapus satu record, dan tiap record pada hapus banyak | Tombol **Hapus** disembunyikan. Hapus banyak yang berisi record terlarang tidak menghapus apa pun dan menampilkan toast merah |
| `can_delete_any(user)` | Hapus banyak | Bulk action **Hapus terpilih** disembunyikan |

Endpoint opsi (`GET /{slug}/options`, bagian 8) boleh dipakai siapa pun yang boleh membuat record atau membuka daftarnya.

Setiap method mengembalikan `laravel::Result<Access>`: `Ok(Access::allow())`, `Ok(Access::deny("…"))` untuk 403 dengan pesan, atau `Ok(Access::deny_as_not_found())` untuk 404 kalau keberadaan record pun harus dirahasiakan. Contohnya `can_delete` di `UserResource` di atas, yang mencegah admin menghapus akunnya sendiri.

Kalau aplikasi sudah punya policy (`#[policy] impl ProductPolicy`), panggil method-nya langsung, karena policy tetap fungsi biasa:

```rust
async fn can_update(user: &User, product: &Product) -> laravel::Result<Access> {
    Ok(ProductPolicy::update(user, product).into())
}
```

Tombol yang disembunyikan bukan pengaman: crate tetap mengecek izin di setiap endpoint, sebelum input divalidasi.

## 8. Resource kedua: Produk dengan kategori dan foto

Produk memperlihatkan bagian yang tidak dipakai Users: relasi yang dipilih dengan mengetik, upload foto, dan komponen custom. Kode lengkapnya ada di aplikasi contoh (`src/admin/products.rs`); potongan pentingnya:

```rust
use inertia_panel_laravel::{OptionSearch, PanelResource, options_url};
use inertia_panel_laravel::StoredFiles;
use laravel::db::Json;
use laravel::http::UploadedFile;

/// Product photos and documents, on the `public` disk, which the app serves at `/storage`.
const PHOTOS: StoredFiles = StoredFiles::new("public", "products", storage_url).max_files(8);
const DOCUMENTS: StoredFiles = StoredFiles::new("public", "products/documents", storage_url).max_files(5);

pub fn storage_url(path: &str) -> String {
    format!("/storage/{path}")
}

impl PanelResource for ProductResource {
    type Panel = Admin;
    // ...
    const SLUG: &'static str = "products";
    const LABEL: &'static str = "Produk";
    const PLURAL_LABEL: &'static str = "Produk";
    const SEARCH: &'static [&'static str] = &["name", "origin", "slug"];
    const ICON: Option<&'static str> = Some("package");
    const GROUP: Option<&'static str> = Some("Toko");

    /// Every page loads the category, including view and edit.
    fn query() -> Builder<Product> {
        Product::query().with(Product::category)
    }

    async fn table() -> laravel::Result<Table> {
        Ok(Table::new()
            // The first photo; without one, the product's card color stands in, as on the shop.
            .column(Column::image("photos").label("Foto").fallback_color("swatch"))
            .column(Column::text("name").label("Produk").description("category").sortable())
            .column(Column::text("price").label("Harga").format(Format::money("IDR").decimals(0)).align(Align::End).sortable())
            // Stays a number, for sorting and the edit form. Zero is red, with "Habis" from record() under it.
            .column(Column::text("stock").label("Stok").format(Format::number()).color("0", Color::Danger).description("stock_note").align(Align::End).sortable())
            // Options from the database: table() and form() are async.
            .filter(Filter::select("category_id").label("Kategori").options(category_options().await?))
            // Low and sold-out stock are counted above the table and on the dashboard.
            .filter(
                Filter::select("stok")
                    .label("Stok")
                    .options([("tersedia", "Tersedia"), ("menipis", "Stok 5 atau kurang"), ("habis", "Habis")])
                    .attention("menipis", Color::Warning)
                    .attention("habis", Color::Danger),
            ))
    }

    fn filter(query: Builder<Product>, name: &str, value: &str) -> Builder<Product> {
        match (name, value) {
            ("category_id", id) => match id.parse::<i64>() {
                Ok(id) => query.filter(Product::category_id.eq(id)),
                Err(_) => query,
            },
            ("stok", "tersedia") => query.filter(Product::stock.gt(0)),
            ("stok", "menipis") => query.filter(Product::stock.gt(0)).filter(Product::stock.le(5)),
            ("stok", "habis") => query.filter(Product::stock.le(0)),
            _ => query,
        }
    }

    /// A red line beside a sold-out product, the rows the "Habis" chip counts.
    fn tone(product: &Product) -> Option<Color> {
        (product.stock <= 0).then_some(Color::Danger)
    }

    async fn form(_op: Operation) -> laravel::Result<Form> {
        Ok(Form::new()
            .section(Section::new().heading("Produk").fields([
                Field::text("name").label("Nama").required(),
                // Searched as the user types, through `options()` below.
                Field::select("category_id").label("Kategori").required().options_url(options_url::<Self>("category_id")?),
                // ...
            ]))
            .section(Section::new().heading("Foto dan dokumen").fields([
                Field::file("photos").label("Foto produk").multiple()
                    .accept("image/png, image/jpeg, image/webp").max_files(8).max_size(2048),
                Field::file("documents").label("Dokumen").multiple()
                    .accept("application/pdf").max_files(5).max_size(5120),
            ])))
    }

    fn infolist() -> Infolist {
        Infolist::new().section(InfoSection::new().heading("Produk").entries([
            // A gallery of the photos; without one, the card color shows above the placeholder.
            Entry::image("photos").label("Foto produk").placeholder("Belum ada foto, kartu toko memakai warna ini").fallback_color("swatch"),
            // Download links.
            Entry::files("documents").label("Dokumen").placeholder("Belum ada dokumen"),
            // ...
        ]))
    }

    fn record(product: &Product) -> Value {
        json!({
            "id": product.id,
            "name": product.name,
            "category_id": product.category_id,
            "category": product.category.try_loaded().map(|category| category.name.clone()),
            // The URLs, for the table, the view page and the edit form; the same `storage_url` as
            // `PHOTOS`, since the form sends them back to keep a file.
            "photos": product.photos.0.iter().map(|p| storage_url(p)).collect::<Vec<_>>(),
            "documents": product.documents.0.iter().map(|p| storage_url(p)).collect::<Vec<_>>(),
            "stock": product.stock,
            // Only for a product that ran out, under its stock in the table.
            "stock_note": (product.stock <= 0).then_some("Habis"),
            "swatch": product.swatch,
            // ...
        })
    }

    async fn options(field: &str, search: &OptionSearch) -> laravel::Result<Vec<SelectOption>> {
        match field {
            "category_id" => {
                search
                    .models(Category::query(), "name", |category| SelectOption::new(category.id.to_string(), &category.name))
                    .await
            }
            _ => Ok(Vec::new()),
        }
    }

    async fn create(_admin: &User, input: SaveProduct) -> laravel::Result<Product> {
        let photos = PHOTOS.sync::<Self>("photos", &[], input.photos_order.as_deref(), &input.photos).await?;
        let documents = match DOCUMENTS.sync::<Self>("documents", &[], input.documents_order.as_deref(), &input.documents).await {
            Ok(documents) => documents,
            Err(error) => {
                // The photos were stored for a product that won't be made.
                photos.discard().await;
                return Err(error);
            }
        };
        let created = create!(Product { name: &input.name, /* ... */ photos: Json(photos.paths.clone()), documents: Json(documents.paths.clone()) }).await;
        if created.is_err() {
            photos.discard().await;
            documents.discard().await;
        }
        created
    }

    async fn update(_admin: &User, mut product: Product, input: UpdateProduct) -> laravel::Result<Product> {
        let photos = PHOTOS.sync::<Self>("photos", &product.photos, input.photos_order.as_deref(), &input.photos).await?;
        // ... documents as in create(), discarding the photos when it fails
        if let Err(error) = update!(product { name: &input.name, /* ... */ }).await {
            photos.discard().await;
            return Err(error);
        }
        // A list the form didn't touch isn't written back, so it can't undo a change saved meanwhile.
        // Once written, a list keeps its new files: discard only one that wasn't.
        if photos.changed
            && let Err(error) = update!(product { photos: Json(photos.paths.clone()) }).await
        {
            photos.discard().await;
            return Err(error);
        }
        // Only once the product is saved, so a product that fails to save keeps its files.
        photos.remove_old().await;

        Ok(product)
    }

    async fn deleted(product: Product) -> laravel::Result<()> {
        PHOTOS.delete_all(&product.photos).await;
        DOCUMENTS.delete_all(&product.documents).await;
        Ok(())
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProduct {
    // ...
    #[validate(
        required.message("Pilih kategori."),
        exists(Category::id).message("Pilih kategori dari daftar."),
        invalid = "Pilih kategori dari daftar."
    )]
    pub category_id: i64,
    // Every uploaded photo must pass; the errors are under `photos`.
    #[validate(
        image.message("Foto harus berupa gambar PNG, JPG, atau WebP."),
        max_kilobytes(2048).message("Foto paling besar 2 MB.")
    )]
    #[serde(default)]
    pub photos: Vec<UploadedFile>,
    /// The photos' order, from the form; absent when they weren't touched.
    pub photos_order: Option<String>,
    #[validate(mimes("pdf").message("Dokumen harus berupa PDF."), max_kilobytes(5120).message("Dokumen paling besar 5 MB."))]
    #[serde(default)]
    pub documents: Vec<UploadedFile>,
    pub documents_order: Option<String>,
}
```

### Relasi yang dipilih dengan mengetik

`Field::select(..).options_url(url)` membuat select dengan kotak pencarian. Opsinya tidak dikirim bersama form; browser memintanya sambil user mengetik:

- `GET /admin/products/options/search?field=category_id&search=kop` → `[{ "value": "1", "label": "Kopi" }, ...]`
- `GET /admin/products/options/search?field=category_id&value=1` → opsi dari nilai yang sudah tersimpan, supaya form ubah bisa menulis "Kopi", bukan "1".

`options_url::<Self>("category_id")` membuat URL itu, dan `PanelResource::options` menjawabnya. `OptionSearch::models(query, kolom_label, ..)` mengurus dua kasus tadi: mencari `kolom_label` yang mengandung kata kunci (tidak peka huruf besar/kecil di Postgres), urut menurut label, paling banyak 50 hasil, atau mengambil record dengan key = `value`. Query-nya bisa dipersempit dulu, misalnya `Category::query().filter(Category::active.eq(true))`.

Untuk daftar pendek yang cukup dikirim bersama form, pakai `.options(..)` biasa ditambah `.searchable()`: kotak pencariannya menyaring di browser saja.

Select ini bisa dipakai dengan keyboard (panah atas/bawah, Enter, Escape) dan dibaca pembaca layar sebagai combobox. Field yang tidak `required` mendapat tombol untuk mengosongkannya.

### Upload file

- **Form mengirim file sebagai multipart.** Begitu ada file yang dipilih, Inertia mengirim seluruh form sebagai `multipart/form-data`, juga untuk `PUT`. Angka dan toggle lalu tiba sebagai teks (`"85000"`, `"1"`), dan input Laravel Rust tetap membacanya sebagai `i64` dan `bool`.
- **Berkas banyak** (`Field::file(..).multiple()`). Nilai di form ubah adalah daftar URL dari `record()`; form menampilkannya berurutan (gambar sebagai thumbnail, berkas lain sebagai nama berkas), dengan tombol geser dan hapus per berkas, drag & drop, dan kotak untuk menambah. Untuk gambar, yang pertama diberi label "Utama". Saat disimpan:
  - tidak disentuh: `photos` dan `photos_order` tidak dikirim, dan `sync` mengembalikan daftar lama;
  - berubah: berkas baru di `photos` (`Vec<UploadedFile>`), urutan akhir di `photos_order` sebagai satu teks JSON, misalnya `["/storage/products/b.jpg","new:0"]`;
  - semua dibuang: `photos_order` = `"[]"`.
- **`StoredFiles::sync::<Self>(field, sebelumnya, order, upload)`** menyimpan berkas baru di disk dan direktorinya (masing-masing di folder acak sendiri, dengan nama dari komputer pengguna yang dibersihkan dan ekstensi menurut isi berkas: `products/documents/<acak>/sertifikat-halal.pdf`, sehingga link dokumen menyebut namanya), menyusun urutan akhir, dan mengembalikan `Synced { paths, .. }`. URL di urutan hanya mempertahankan berkas kalau sama dengan `url(path)` salah satu berkas record itu sendiri; URL lain diabaikan, jadi `url` harus sama dengan yang dipakai `record()`. Lebih dari `max_files` menjadi galat validasi pada `photos`; urutan yang tidak terbaca, pada `photos_order`.
- **`synced.remove_old()`** menghapus berkas yang dibuang. Panggil setelah record tersimpan, supaya record yang gagal disimpan masih punya berkasnya. **`synced.discard()`** menghapus berkas yang baru disimpan untuk form ini, kalau record-nya tidak jadi tersimpan (field lain gagal, atau simpannya gagal). **`delete_all(&paths)`** dipakai di `deleted(model)`, yang berjalan setelah record dihapus, sendiri maupun lewat hapus banyak. Ketiganya ikut menghapus folder berkasnya, dan berkas yang gagal dihapus hanya dicatat di log, karena record-nya sudah tersimpan atau terhapus.
- **Berkas tanpa urutan** (misalnya dari klien API yang hanya mengirim `photos[]`) ditambahkan setelah berkas lama.
- **Ekstensi berkas** mengikuti jenis yang terdeteksi dari isinya. Kalau jenisnya tidak terdeteksi, hanya teks polos (`txt`, `csv`, `tsv`, `md`, `log`) yang mempertahankan ekstensinya; yang lain, misalnya `.html` atau `.svg`, disimpan sebagai `.bin`, supaya tidak bisa menjalankan skrip dari alamat aplikasi.
- **`synced.changed`** bernilai `false` kalau form tidak menyentuh field itu; kolomnya tidak perlu ditulis ulang, supaya tidak menimpa perubahan yang disimpan orang lain di sela itu.
- **Batas di form.** `.max_files(n)`, `.max_size(kb)`, dan `.accept(..)` membuat form menolak berkas yang tidak cocok sebelum dikirim, dengan pesan di bawah field. Server tetap memvalidasi: aturan file Laravel Rust di `Vec<UploadedFile>` berlaku untuk setiap berkas (`image` memeriksa isi file dan menolak SVG, `mimes("pdf")`, `max_kilobytes(2048)`). Batas satu form, berkas termasuk, adalah `MAX_UPLOAD_MEGABYTES` resource, bawaannya 16 MB; form yang lebih besar ditolak dengan `413`. Naikkan untuk form dengan banyak berkas: 8 foto 2 MB dan 5 dokumen 5 MB butuh sekitar 41 MB, jadi Produk memakai 48.
- **Berkas tunggal** (`Field::file(..)` tanpa `multiple`) tetap bisa dipakai: nilainya satu URL, berkas baru dikirim sebagai `UploadedFile`, dan berkas yang dihapus mengirim `remove_<nama field>: true`. Simpan dengan `file.store(dir).disk("public")`.
- **Kolom dan entry `image`** menampilkan gambar dari URL di record: thumbnail di tabel (untuk daftar, yang pertama), gambar besar di halaman detail, atau galeri untuk daftar. **`Entry::files`** menampilkan link unduh dengan nama berkas.

### Perlu dilihat

`.attention(nilai, warna)` pada `Filter` menandai opsi yang perlu ditindak. Pakai `Color::Danger` atau `Color::Warning`, yang punya warna chip sendiri; warna lain tetap digambar, dengan nada lembutnya.

- **Di atas tabel.** Panel menghitung record yang cocok dengan setiap opsi bertanda lewat `filter()` milik resource. Hasilnya tampil sebagai chip di bawah kotak cari, misalnya "2 stok 5 atau kurang" dan "1 habis". Klik chip memasang filter itu, dan klik lagi melepasnya.
- **Di Dasbor.** Chip yang sama muncul di kartu `DashboardWidget::attention(..)`, untuk setiap resource yang lolos `can_view_any`. Urutannya mengikuti urutan resource di `resources()`. Kalau tidak ada resource bertanda yang boleh dibuka user, kartunya tidak tampil, bukan "Semua aman".
- **Hitungan.** Angkanya dihitung atas semua record, tidak ikut pencarian atau filter yang sedang dipakai. Opsi tanpa record tidak ditampilkan. Biayanya satu `COUNT` per opsi bertanda setiap kali halaman dibuka. Saat user mencari, mengurutkan, memfilter, atau pindah halaman, tabel memuat ulang tanpa `table.attention`, jadi hitungan tidak diulang dan chip yang ada tetap tampil. Setelah menyimpan atau menghapus, hitungannya diperbarui.
- **`fn tone(model)`** memberi garis warna di sisi kiri baris, misalnya baris yang dihitung chip. Bawaannya `None`.

> **Penting:** setiap nilai yang ditandai harus ditangani di `fn filter`. Kalau tidak, filter bawaan mencari kolom bernama sama, dan untuk `stok` kolom itu tidak ada. Query tidak tersaring, sehingga chip menghitung **semua** record. Tandai juga hanya nilai yang ada di `options`, karena tanda untuk nilai lain diabaikan.

### Aksi kustom

Tombol selain lihat, ubah, dan hapus dideklarasikan di `fn actions`. Setiap aksi dibuat dengan
`Self::action("nama")`, lalu diberi label, tampilan, dan kerjanya:

```rust
use inertia_panel_laravel::{Actions, Download, fail};

fn actions(list: &mut Actions<Self>) {
    // Aksi sederhana dengan konfirmasi: satu query untuk semua produk terpilih.
    list.add(
        Self::action("mark-sold-out")
            .label("Tandai habis")
            .icon("ban")
            .color(Color::Warning)
            .confirm("Tandai produk ini habis?")
            .description("Stoknya menjadi 0, jadi produk tidak bisa dipesan sampai stok ditambah.")
            .success("{count} produk ditandai habis")
            .can(|_, product| async move {
                Ok(if product.stock > 0 { Access::allow() } else { Access::deny("Stok sudah habis.") })
            })
            .all(|products, _, _| async move {
                let ids: Vec<i64> = products.iter().map(|p| p.id).collect();
                Product::query().filter(Product::id.is_in(&ids)).update().stock(0).await?;
                Ok(())
            }),
    );
    // Aksi dengan form: isiannya divalidasi sebagai `AddStock`.
    list.add(
        Self::action("add-stock")
            .label("Tambah stok")
            .icon("plus")
            .form::<AddStock>(Form::fields([Field::number("amount").label("Jumlah").required()]))
            // `stock = stock + amount` in the database, so an order placed meanwhile isn't lost.
            .each(|product, input, _| async move {
                let added = Product::query()
                    .filter(Product::id.eq(product.id))
                    .filter(Product::stock.le(MAX_STOCK - input.amount))
                    .increment(Product::stock, input.amount)
                    .await?;
                if added == 0 {
                    return Err(fail("Stok terlalu besar"));
                }
                Ok(())
            })
            .bulk(),
    );
    // Aksi unduh.
    list.add(
        Self::action("export-csv")
            .label("Ekspor CSV")
            .icon("download")
            .bulk_only()
            .download(|products, _| async move { Ok(Download::new("produk.csv", products_csv(&products))) }),
    );
}

#[laravel::input]
#[validate(authenticated)]
pub struct AddStock {
    #[validate(
        required.message("Jumlah wajib diisi."),
        min_value(1).message("Jumlah minimal 1."),
        max_value(100_000).message("Jumlah paling banyak 100.000.")
    )]
    pub amount: i32,
}
```

- **Letak tombol.** Bawaannya di setiap baris tabel dan di header halaman detail. `.bulk()`
  menambahkannya untuk baris terpilih, `.bulk_only()` hanya untuk baris terpilih.
- **Label.** Bawaannya dibuat dari nama (`add-stock` → "Add stock"), jadi aplikasi berbahasa
  Indonesia mengisi `.label(..)`. Nama hanya boleh huruf kecil, angka, `-`, dan `_`, karena menjadi
  bagian URL; `view`, `edit`, dan `delete` sudah dipakai panel. Kesalahan seperti ini menghentikan
  aplikasi saat dijalankan, bukan saat halaman dibuka.
- **Kerja.** Pilih satu:
  - `.each(|record, input, user| ..)` dijalankan per record, berurutan. `input` berupa `Arc`, jadi
    `input.amount` langsung bisa dibaca.
  - `.all(|records, input, user| ..)` dijalankan sekali untuk semua record. Pakai ini untuk satu
    query atau transaksi.
  - `.download(|records, user| ..)` mengembalikan `Download` (dari laravel: `Download::new(nama, isi)`,
    jenis isi dari nama berkas). Aksi unduh tidak punya form.
- **Gagal.** `Err(fail("pesan"))` menghentikan aksi dan menampilkan pesannya sebagai toast merah.
  Di `.each`, record sebelumnya tetap berubah dan toast menyebut berapa yang sudah selesai; tidak ada
  transaksi. Error lain (misalnya dari database) diteruskan seperti di handler biasa.
- **Form.** `.form::<T>(form)` membuka modal berisi form itu, dengan nilai awal tiap field (`default_value`). `T` adalah input `#[laravel::input]`
  biasa. Galatnya tampil di bawah field di modal. Panggil `.form` sebelum `.each`/`.all`.
- **Izin.** Bawaannya mengikuti `can_update`, atau `can_view` untuk aksi unduh, yang hanya membaca.
  `.can(|user, record| ..)` menggantinya. Tombol baris dan tombol header hanya tampil kalau
  diizinkan. Kalau satu saja record terpilih ditolak, tidak ada yang dijalankan.
- **Pilihan kosong** (`ids: []`) ditolak dengan galat pada `ids`, dan aksi tidak dijalankan.
- **Toast.** Bawaannya "Tambah stok: 2 produk selesai". `.success("..")` menggantinya; `{count}`
  diganti jumlah record.
- **Jalurnya.** Aksi biasa dikirim ke `POST /admin/products/actions` sebagai
  `{ action, ids, data }`. Aksi unduh dibuka browser di
  `GET /admin/products/actions/export-csv/download?ids[]=1&ids[]=2`;
  penolakannya (nama tak dikenal, pilihan tak terbaca, izin) kembali ke halaman asal sebagai toast.
- **Unduhan sebaiknya hanya membaca.** Route-nya `GET`, jadi link dari situs lain bisa memicunya
  selama pengguna sedang masuk. Kerja yang mengubah data, misalnya "tandai sudah diekspor", taruh di
  `.each`/`.all`, yang lewat `POST` dengan perlindungan CSRF.

### Kunci record

`type Model` boleh memakai kunci apa pun yang didukung laravel-rust: integer (`i64`, `i32`, ...),
`Uuid`, `Ulid`, atau `String`. Contohnya kupon di toko-online, yang id-nya UUID v7:

```rust
#[model]
pub struct Coupon {
    pub id: laravel::str::Uuid,
    pub code: String,
    // ...
}

impl PanelResource for CouponResource {
    type Model = Coupon;
    // ...
}
```

- **URL** memakai kunci itu: `/admin/coupons/01a25e88-2db3-7797-a071-236db9bb21b1`. Bentuk lain yang
  dibaca tipe kuncinya (UUID huruf besar atau tanpa tanda hubung) juga menemukan record, dan tautan di
  halaman selalu memakai bentuk bakunya. Segmen yang bukan kunci, misalnya `/admin/coupons/abc`,
  menjawab 404, sama seperti kunci yang tidak ada.
- **`ids` aksi** boleh berupa angka atau teks JSON, lalu dibaca sebagai tipe kunci; React mengirim
  `id` baris apa adanya. Nilai yang tidak terbaca (angka untuk kunci UUID, teks rusak) menjadi galat
  validasi pada `ids` ("Pilihan data tidak dikenali.") dan tidak ada yang dijalankan.
- **`ids[]` unduhan** dan **`value` opsi** di-parse dengan `FromStr`, masing-masing utuh.
- `KeyOf<R>` adalah tipe kunci sebuah resource, untuk kode sendiri yang memerlukannya.
- **Kunci `String`** (diisi dari form) ditulis di URL dengan escape, jadi `KAOS/M` menjadi
  `/admin/x/KAOS%2FM`, dan koma atau spasi di dalamnya tetap utuh. Satu batasnya: `create` tidak bisa
  dipakai sebagai kunci, karena `/admin/x/create` adalah halaman buat. Validasi kolom kuncinya,
  misalnya dengan `regex`, kalau pengguna yang mengisinya.
- **Kolom kunci bernama lain** (misalnya `code`): baris dan halaman lihat tetap mendapat `id` berisi
  kunci itu, karena React memakai `id` untuk URL, pilihan, dan aksi.
- **Kunci newtype** (`#[derive(Newtype)]`) belum didukung: tipe kunci harus bisa dibaca dari teks
  (`FromStr`).

### Hal lain

- **Nilai awal.** `Field::toggle("active").default_value(true)` membuat form buat mulai dengan toggle
  menyala; nilai awal apa pun yang bisa diserialisasi boleh dipakai, misalnya angka atau teks. Form
  ubah tetap menampilkan nilai record. Nilai awal tidak ikut dikirim bersama field; adapter
  memasukkannya ke `values`.
- **Relasi.** `query()` dipakai di semua halaman, termasuk detail, ubah, simpan, dan hapus. Karena itu `.with(..)` dan scope di sana (misalnya data milik satu toko saja) selalu berlaku, dan id yang tidak lolos query menghasilkan 404.
- **Route key bukan id.** Model `Product` dicari lewat `slug` di halaman toko. Panel selalu memakai id (`/admin/products/{product:id}`), jadi keduanya tidak saling mengganggu. `unique(Product::slug, ignore = route("product"))` tetap bekerja.
- **Select ke kolom angka.** Select mengirim `"3"` sebagai teks, dan input `category_id: i64` menerimanya. `exists(Category::id)` memeriksa kategorinya.
- **Field angka kosong** dikirim sebagai `null`, jadi `required` atau tipe `i64` melaporkan "wajib diisi", bukan error format.
- **Komponen custom.** `Field::custom("swatch", "color")` dan `Entry::custom("swatch", "swatch")` digambar komponen yang didaftarkan aplikasi sendiri:

```tsx
// resources/js/admin/components.tsx, diimpor sekali dari app.tsx
import { controlClass, FieldShell, registerEntry, registerField, type FieldComponentProps } from 'inertia-panel';

function ColorField({ field, value, error, onChange, id, describedBy }: FieldComponentProps) {
    const color = typeof value === 'string' ? value : '';
    const valid = /^#[0-9a-f]{6}$/i.test(color);
    return (
        <FieldShell field={field} id={id} error={error}>
            <span className="flex gap-2">
            {/* The picker shows the color the field holds: an empty field is an empty box, not black. */}
            <span className="relative size-10 flex-none rounded-md border border-[var(--ip-input)]" style={{ background: valid ? color : 'transparent' }}>
                <input type="color" aria-label={`${field.label}: pilih warna`} value={valid ? color : '#000000'} onChange={(e) => onChange(e.target.value)} className="absolute inset-0 size-full cursor-pointer opacity-0" />
            </span>
            <input id={id} aria-describedby={describedBy} value={color} onChange={(e) => onChange(e.target.value)} className={controlClass} />
            </span>
        </FieldShell>
    );
}

registerField('color', ColorField);
registerEntry('swatch', ({ value }) => <span style={{ display: 'inline-block', width: 20, height: 20, borderRadius: 6, background: String(value) }} />);
```

## 9. Yang bisa diatur di trait

Di `Panel`:

| Item | Wajib | Bawaan |
|---|---|---|
| `type User` | ya | User aplikasi (`Authenticatable + Serialize`) |
| `PATH` | | `/admin` |
| `LOCALE` | | `en`. `id` untuk teks bahasa Indonesia, di backend dan di React |
| `can_access(user)` | ya | |
| `resources(resources)` | ya | |
| `widgets(user)` | | Tidak ada: dashboard hanya berisi judulnya |
| `layout(panel)` | | Nama aplikasi sebagai brand, aksen biru polos, tanpa tombol mode gelap, tanpa menu tambahan |
| `account(user)` | | `id`, `name`, `email`, `avatar` dari field user yang bernama sama |
| `texts()` | | `PanelTexts::for_locale(LOCALE)`: teks dashboard, menu keluar, dan `login` (isi `login.description` untuk kalimat di bawah judul login) |

Di `PanelResource`:

| Item | Wajib | Bawaan |
|---|---|---|
| `type Panel` | ya | Panel tempat resource berada |
| `type Model` | ya | Model dengan kunci apa pun yang didukung laravel-rust: integer, `Uuid`, `Ulid`, `String` (lihat "Kunci record" di bagian 8) |
| `type Store`, `type Update` | ya | Input `#[laravel::input]` |
| `SLUG`, `LABEL`, `PLURAL_LABEL` | ya | |
| `SEARCH` | | Kosong: kotak cari tidak menyaring apa pun |
| `ICON` | | Tanpa ikon di sidebar |
| `GROUP` | | Tanpa grup: langsung di bawah Dasbor |
| `MAX_UPLOAD_MEGABYTES` | | 16: form buat/ubah yang lebih besar, berkas termasuk, ditolak dengan `413` |
| `query()` | ya | |
| `table()`, `form(op)`, `infolist()` | ya | |
| `default_query()` | | 10 baris per halaman, urut menurut key |
| `record(model)` | | Semua kolom model lewat `Serialize` |
| `title(model)` | ya | |
| `subtitle(model)` | | Tidak ada |
| `tone(model)` | | Tidak ada garis warna di baris |
| `filter(query, name, value)` | | Kolom bernama sama harus sama dengan nilainya |
| `widgets()` | | Tidak ada |
| `options(field, search)` | | Tidak ada opsi |
| `create(user, input)`, `update(user, model, input)` | ya | |
| `deleted(model)` | | Tidak melakukan apa pun. Galatnya dicatat di log, tidak ditampilkan: record-nya sudah terhapus, dan di hapus banyak hook record lain tetap berjalan |
| `delete_warning()` | | Dialog hapus tanpa keterangan |
| `actions(list)` | | Tidak ada aksi kustom (lihat "Aksi kustom" di bagian 8) |
| `texts()` | | `Texts::for_locale(Panel::LOCALE, LABEL)`. Ganti satu teks dengan `Texts { created: "…".into(), ..Texts::indonesian(Self::LABEL) }` |
| `can_view_any`, `can_view`, `can_create`, `can_update`, `can_delete`, `can_delete_any` | | Semua diizinkan (lihat bagian 7) |

Halaman yang tidak cocok dengan pola CRUD (laporan, wizard) tetap bisa dibuat dengan handler biasa memakai crate `inertia-panel` saja: isi `IndexPage`, `FormPage`, `ViewPage`, atau `DashboardPage` sendiri lalu kirim dengan `inertia::render(..)`. Contoh skema lengkap ada di `rust/tests/common/users.rs`.

## 10. Tes

```rust
// tests/admin_users.rs
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_users_table_searches(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    create!(User::factory() { name: "Rina Marlina", email: "rina@contoh.id" }).await?;
    User::factory().count(2).create().await?;

    app.get("/admin/users?search=rina")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("resource.name", "users")
        .has_count("records.data", 1)
        .equals("records.data.0.email", "rina@contoh.id")
        .equals("panel.navigation.2.items.0.active", true);

    Ok(())
}

#[laravel::test]
async fn a_new_user_needs_a_unique_email(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    create!(User::factory() { email: "rina@contoh.id" }).await?;

    app.post("/admin/users")
        .acting_as(&admin)
        .from("/admin/users/create")
        .header("X-Inertia", "true")
        .header("content-type", "application/json")
        .body(json!({ "name": "Rina", "email": "rina@contoh.id", "password": "" }).to_string())
        .await
        .assert_redirect_back_with_errors(&["email", "password"]);

    Ok(())
}

#[laravel::test]
async fn shoppers_are_kept_out(app: Application) -> laravel::Result<()> {
    let shopper = User::factory().create().await?;

    app.get("/admin/users").await.assert_redirect_to("/admin/login");
    app.get("/admin/users").acting_as(&shopper).await.assert_forbidden();

    Ok(())
}
```

```rust
// tests/admin_panel.rs: upload, as the form sends it
use laravel::http::client::Attachment;
use laravel::storage;

#[laravel::test]
async fn an_admin_uploads_a_product_photo(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let admin = User::factory().admin().create().await?;
    let kopi = Category::factory().create().await?;

    app.post("/admin/products")
        .acting_as(&admin)
        // One `photos[]` per file, and the order as the form sends it.
        .attach("photos[]", Attachment::fake_image("kopi.png", 640, 480))
        .form([("name", "Kopi Gayo"), ("slug", "kopi-gayo"), ("category_id", kopi.id.to_string().as_str()), ("photos_order", r#"["new:0"]"#) /* ... */])
        .await
        .assert_redirect();

    let product = Product::query().filter(Product::slug.eq("kopi-gayo")).first_or_fail().await?;
    disk.assert_exists(&product.photos.0[0]).await;

    Ok(())
}
```

- **Setiap request ke panel butuh `.acting_as(&admin)`.** Tanpa itu, tes mendapat redirect ke halaman login.
- **Jangan panggil `.component("admin/resources/index")`.** Assertion itu juga memeriksa bahwa file halamannya ada di `resources/js/pages`, sedangkan halaman panel ada di paket npm, jadi tesnya selalu gagal. Periksa props-nya, atau bandingkan `response.assert_inertia().page().component` langsung.
- **Tes validasi harus meniru request Inertia.** `.json(..)` memasang `Accept: application/json`, sehingga Laravel menjawab 422 berisi JSON, bukan redirect balik. Kirim header `X-Inertia` dan body JSON lewat `.body(..)` seperti contoh di atas; begitulah browser mengirimnya.
- Untuk mengecek toast, ikuti redirect-nya: `.follow_redirects().await.assert_inertia().flash("toast.title", "User dibuat")`.
- Endpoint opsi menjawab JSON: `.assert_json(json!([{ "value": "1", "label": "Kopi" }]))`.

## Catatan

- Setelah PUT/PATCH/DELETE, Laravel Rust otomatis mengubah redirect 302 menjadi 303.
- Kirim tanggal dan angka mentah dari model (`"created_at": user.created_at`), lalu pasang `.format(Format::date())` di kolom atau entry. Browser menulisnya sesuai locale, misalnya "5 Des 2026". Timestamp memakai zona waktu browser, kecuali `layout()` memanggil `.timezone("Asia/Jakarta")`. Lihat [contract.md](https://github.com/alfianm/inertia-panel/blob/main/docs/contract.md#format-nilai).
- `LOCALE` di `Panel` mengatur teks yang ditulis backend (tombol, judul, toast) dan yang ditulis React ("Menampilkan 1–10 dari 42", "Semua email"). Satu teks React bisa diganti dengan `.string("table.search", "Telusuri")` di `layout()`. Daftar kuncinya ada di [contract.md](https://github.com/alfianm/inertia-panel/blob/main/docs/contract.md#bahasa).
- Pesan validasi bawaan Laravel Rust tetap berbahasa Inggris, misalnya "The email field is required." di form login. Ganti per aturan dengan `.message("…")`.

## Batasan saat ini

- Key model harus `i64`.
- Hapus memakai query `DELETE`, jadi event model saat menghapus tidak berjalan. Pakai `deleted(model)` untuk pekerjaan setelah hapus.
- Bulk action bawaan baru **hapus**. Action lain butuh handler sendiri.
- Login panel memakai email. User yang login dengan kolom lain (`#[auth(username)]`) butuh form login sendiri.
- Satu field file menyimpan satu file. Field `multiple` sudah dikirim browser sebagai daftar file, tetapi menyimpan dan menampilkan beberapa file masih harus ditulis sendiri.
- Grafik dashboard digambar sendiri tanpa library: batang dan garis saja, tanpa zoom atau tooltip interaktif selain `title` bawaan browser.
