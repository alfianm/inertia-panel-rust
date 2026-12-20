/// Words the panel writes for a resource. Each one can be changed.
#[derive(Clone, Debug)]
pub struct Texts {
    pub new: String,
    pub new_crumb: String,
    pub create: String,
    pub save: String,
    pub cancel: String,
    pub view: String,
    pub edit: String,
    pub delete: String,
    pub delete_selected: String,
    pub delete_one_heading: String,
    pub delete_many_heading: String,
    pub created: String,
    pub updated: String,
    pub deleted: String,
    /// `{count}` is replaced.
    pub deleted_many: String,
    /// When another table still points at the record.
    pub in_use: String,
    pub in_use_many: String,
    /// When bulk delete includes a record the user may not delete.
    pub denied_many: String,
    pub unknown_action: String,
    /// A custom action is done. `{action}` and `{count}` are replaced.
    pub action_done: String,
    /// A custom action stopped at a record. `{action}`, `{title}`, `{message}` and `{count}` (the
    /// records done before it) are replaced.
    pub action_stopped: String,
    /// A custom action includes a record the user may not run it on. `{action}` is replaced.
    pub action_denied: String,
    /// More files than a field takes. `{max}` is replaced.
    pub too_many_files: String,
    /// The order of a field's files can't be read.
    pub files_order: String,
    /// The selected records of an action can't be read, such as a number for a UUID key.
    pub invalid_ids: String,
}

impl Texts {
    /// Indonesian for `id` and its regions, such as `id-ID`; English otherwise.
    pub fn for_locale(locale: &str, label: &str) -> Self {
        match locale.split(['-', '_']).next() {
            Some("id") => Self::indonesian(label),
            _ => Self::english(label),
        }
    }

    pub fn english(label: &str) -> Self {
        let lower = label.to_lowercase();
        Self {
            new: format!("New {lower}"),
            new_crumb: "New".into(),
            create: format!("Create {lower}"),
            save: "Save changes".into(),
            cancel: "Cancel".into(),
            view: "View".into(),
            edit: "Edit".into(),
            delete: "Delete".into(),
            delete_selected: "Delete selected".into(),
            delete_one_heading: format!("Delete this {lower}?"),
            delete_many_heading: "Delete the selected records?".into(),
            created: format!("{label} created"),
            updated: "Changes saved".into(),
            deleted: format!("{label} deleted"),
            deleted_many: "{count} records deleted".into(),
            in_use: format!("This {lower} is still used by other records, so it can't be deleted."),
            in_use_many: "Some selected records are still in use. Nothing was deleted.".into(),
            denied_many: "You may not delete some of the selected records. Nothing was deleted."
                .into(),
            unknown_action: "Unknown action.".into(),
            action_done: "{action}: done for {count} records".into(),
            action_stopped: "{action} stopped at {title}: {message}. {count} done before it."
                .into(),
            action_denied:
                "You may not run {action} on some of the selected records. Nothing was run.".into(),
            too_many_files: "At most {max} files.".into(),
            files_order: "The file order couldn't be read. Try again.".into(),
            invalid_ids: "The selection couldn't be read.".into(),
        }
    }

    pub fn indonesian(label: &str) -> Self {
        let lower = label.to_lowercase();
        Self {
            new: format!("{label} baru"),
            new_crumb: "Baru".into(),
            create: format!("Buat {lower}"),
            save: "Simpan perubahan".into(),
            cancel: "Batal".into(),
            view: "Lihat".into(),
            edit: "Ubah".into(),
            delete: "Hapus".into(),
            delete_selected: "Hapus terpilih".into(),
            delete_one_heading: format!("Hapus {lower} ini?"),
            delete_many_heading: format!("Hapus {lower} terpilih?"),
            created: format!("{label} dibuat"),
            updated: "Perubahan disimpan".into(),
            deleted: format!("{label} dihapus"),
            deleted_many: format!("{{count}} {lower} dihapus"),
            in_use: format!("{label} ini masih dipakai data lain, jadi tidak bisa dihapus."),
            in_use_many: format!(
                "Sebagian {lower} terpilih masih dipakai data lain. Tidak ada yang dihapus."
            ),
            denied_many: format!(
                "Kamu tidak boleh menghapus sebagian {lower} terpilih. Tidak ada yang dihapus."
            ),
            unknown_action: "Action ini tidak dikenal.".into(),
            action_done: format!("{{action}}: {{count}} {lower} selesai"),
            action_stopped: format!(
                "{{action}} berhenti di {{title}}: {{message}}. {{count}} {lower} sebelumnya sudah selesai."
            ),
            action_denied: format!(
                "Kamu tidak boleh menjalankan {{action}} untuk sebagian {lower} terpilih. Tidak ada yang dijalankan."
            ),
            too_many_files: "Paling banyak {max} berkas.".into(),
            files_order: "Urutan berkas tidak terbaca. Coba lagi.".into(),
            invalid_ids: "Pilihan data tidak dikenali.".into(),
        }
    }
}

/// Words on the login page and in its errors.
#[derive(Clone, Debug)]
pub struct LoginTexts {
    pub heading: String,
    pub description: Option<String>,
    pub email: String,
    pub password: String,
    pub remember: String,
    pub submit: String,
    /// The email field left empty.
    pub email_required: String,
    /// The password field left empty.
    pub password_required: String,
    /// A wrong email or password.
    pub failed: String,
    /// Right password, but `Panel::can_access` says no.
    pub no_access: String,
    /// `{seconds}` is replaced.
    pub throttled: String,
}

impl LoginTexts {
    /// Indonesian for `id` and its regions, such as `id-ID`; English otherwise.
    pub fn for_locale(locale: &str) -> Self {
        match locale.split(['-', '_']).next() {
            Some("id") => Self::indonesian(),
            _ => Self::english(),
        }
    }

    pub fn english() -> Self {
        Self {
            heading: "Sign in".into(),
            description: None,
            email: "Email".into(),
            password: "Password".into(),
            remember: "Remember me".into(),
            submit: "Sign in".into(),
            email_required: "Enter your email address.".into(),
            password_required: "Enter your password.".into(),
            failed: "These credentials do not match our records.".into(),
            no_access: "This account can't use the panel.".into(),
            throttled: "Too many attempts. Try again in {seconds} seconds.".into(),
        }
    }

    pub fn indonesian() -> Self {
        Self {
            heading: "Masuk".into(),
            description: None,
            email: "Email".into(),
            password: "Password".into(),
            remember: "Ingat saya".into(),
            submit: "Masuk".into(),
            email_required: "Isi alamat email.".into(),
            password_required: "Isi password.".into(),
            failed: "Email atau password salah.".into(),
            no_access: "Akun ini tidak punya akses ke panel.".into(),
            throttled: "Terlalu banyak percobaan. Coba lagi dalam {seconds} detik.".into(),
        }
    }
}

/// Words of the panel itself: the dashboard, the user menu and the login page.
#[derive(Clone, Debug)]
pub struct PanelTexts {
    /// The dashboard's title and its link in the navigation.
    pub dashboard: String,
    pub sign_out: String,
    pub login: LoginTexts,
}

impl PanelTexts {
    /// Indonesian for `id` and its regions, such as `id-ID`; English otherwise.
    pub fn for_locale(locale: &str) -> Self {
        match locale.split(['-', '_']).next() {
            Some("id") => Self::indonesian(),
            _ => Self::english(),
        }
    }

    pub fn english() -> Self {
        Self {
            dashboard: "Dashboard".into(),
            sign_out: "Sign out".into(),
            login: LoginTexts::english(),
        }
    }

    pub fn indonesian() -> Self {
        Self {
            dashboard: "Dasbor".into(),
            sign_out: "Keluar".into(),
            login: LoginTexts::indonesian(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{PanelTexts, Texts};

    #[test]
    fn locale_picks_the_language() {
        assert_eq!(PanelTexts::for_locale("id_ID").sign_out, "Keluar");
        assert_eq!(PanelTexts::for_locale("fr").login.heading, "Sign in");
        assert_eq!(Texts::for_locale("id", "Produk").created, "Produk dibuat");
        assert_eq!(Texts::for_locale("id-ID", "Produk").new, "Produk baru");
        assert_eq!(Texts::for_locale("en", "User").new, "New user");
        assert_eq!(Texts::for_locale("fr", "User").save, "Save changes");
    }
}
