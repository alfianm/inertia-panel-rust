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
        inertia_panel::Query::new()
            .sort("created_at", Direction::Desc)
            .per_page(10)
    }

    async fn table() -> laravel::Result<Table> {
        Ok(Table::new()
            .heading("Semua pengguna")
            .searchable("Cari nama atau email")
            .column(
                Column::text("name")
                    .label("Pengguna")
                    .description("email")
                    .avatar()
                    .sortable(),
            )
            .column(Column::boolean("verified").label("Email terverifikasi"))
            .column(Column::boolean("is_admin").label("Admin"))
            .column(
                Column::text("created_at")
                    .label("Bergabung")
                    .format(Format::date())
                    .sortable()
                    .toggleable(),
            )
            // Accounts that never verified their email are counted above the table and on the
            // dashboard, under "Perlu dilihat".
            .filter(
                Filter::select("verified")
                    .label("Email")
                    .options([("ya", "Terverifikasi"), ("tidak", "Belum diverifikasi")])
                    .attention("tidak", Color::Warning),
            )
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
            Operation::Edit => Field::password("password")
                .label("Password baru")
                .helper_text("Kosongkan kalau tidak diganti"),
        };

        Ok(Form::new().section(
            Section::new()
                .heading("Akun")
                .description("Nama dan cara masuk")
                .columns(2)
                .fields([
                    Field::text("name").label("Nama").required(),
                    Field::email("email").required(),
                    password,
                    Field::toggle("is_admin")
                        .label("Akses admin")
                        .helper_text("Bisa masuk ke panel ini"),
                ]),
        ))
    }

    fn infolist() -> Infolist {
        Infolist::new()
            .columns(3)
            .section(
                InfoSection::new()
                    .columns(1)
                    .span(Span::Cols(1))
                    .align(Align::Center)
                    .entries([Entry::avatar("name"), Entry::text("name").hidden_label().large()]),
            )
            .section(
                InfoSection::new()
                    .heading("Detail")
                    .columns(2)
                    .span(Span::Cols(2))
                    .entries([
                        Entry::text("email"),
                        Entry::boolean("verified")
                            .label("Status email")
                            .bool_labels("Terverifikasi", "Belum diverifikasi"),
                        Entry::boolean("is_admin")
                            .label("Akses admin")
                            .bool_labels("Bisa masuk panel", "Tidak"),
                        Entry::text("created_at")
                            .label("Bergabung")
                            .format(Format::date().style(DateStyle::Long)),
                        Entry::text("updated_at")
                            .label("Terakhir diubah")
                            .format(Format::datetime()),
                    ]),
            )
    }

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

    /// A line beside the rows the "belum diverifikasi" chip counts.
    fn tone(user: &User) -> Option<Color> {
        user.email_verified_at.is_none().then_some(Color::Warning)
    }

    async fn create(_admin: &User, input: StoreUser) -> laravel::Result<User> {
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

        update!(user {
            name: &input.name,
            email: &input.email,
            is_admin: input.is_admin,
        })
        .await?;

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
    #[validate(
        required.message("Nama wajib diisi."),
        max_length(255).message("Nama paling panjang 255 karakter.")
    )]
    pub name: String,
    #[validate(
        required.message("Email wajib diisi."),
        email.message("Tulis alamat email yang benar, misalnya nama@contoh.com."),
        max_length(255).message("Email paling panjang 255 karakter."),
        unique(User::email).message("Email ini sudah dipakai akun lain.")
    )]
    pub email: String,
    #[validate(
        required.message("Password wajib diisi."),
        password.message("Password minimal 8 karakter.")
    )]
    pub password: Password,
    #[serde(default)]
    pub is_admin: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUser {
    #[validate(
        required.message("Nama wajib diisi."),
        max_length(255).message("Nama paling panjang 255 karakter.")
    )]
    pub name: String,
    #[validate(
        required.message("Email wajib diisi."),
        email.message("Tulis alamat email yang benar, misalnya nama@contoh.com."),
        max_length(255).message("Email paling panjang 255 karakter."),
        unique(User::email, ignore = route("user")).message("Email ini sudah dipakai akun lain.")
    )]
    pub email: String,
    #[validate(password.message("Password minimal 8 karakter."))]
    pub password: Option<Password>,
    #[serde(default)]
    pub is_admin: bool,
}
