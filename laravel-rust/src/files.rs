//! Files of a `multiple` file field: storing the new ones in the order the form gives, and
//! deleting the ones it left out.

use laravel::http::UploadedFile;
use laravel::storage;
use laravel::validation::invalid;

use crate::resource::PanelResource;

/// Where a `multiple` file field's files are stored, and the URL the form shows for each:
///
/// ```ignore
/// const PHOTOS: StoredFiles = StoredFiles::new("public", "products", |path| format!("/storage/{path}")).max_files(8);
///
/// let synced = PHOTOS.sync::<Self>("photos", &product.photos, input.photos_order.as_deref(), &input.photos).await?;
/// if synced.changed {
///     if let Err(error) = update!(product { photos: Json(synced.paths.clone()) }).await {
///         synced.discard().await; // the new files are for a list that wasn't saved
///         return Err(error);
///     }
/// }
/// synced.remove_old().await;
/// ```
///
/// `url` must give the URLs the record shows the form, since the form sends them back to keep a file.
#[derive(Clone, Copy, Debug)]
pub struct StoredFiles {
    disk: &'static str,
    directory: &'static str,
    url: fn(&str) -> String,
    max_files: Option<usize>,
}

/// The field's files after [`StoredFiles::sync`]: `paths` in the order the form gave, and the files
/// it left out, which [`remove_old`](Self::remove_old) deletes once the record is saved.
#[derive(Debug)]
#[must_use = "call `remove_old` after saving the record, or the files left out stay on the disk"]
pub struct Synced {
    pub paths: Vec<String>,
    /// Whether the form changed the field. When it didn't, `paths` are the record's own, and the
    /// column needn't be written: writing it could undo a change someone saved meanwhile.
    pub changed: bool,
    removed: Vec<String>,
    added: Vec<String>,
    disk: &'static str,
    directory: &'static str,
}

impl StoredFiles {
    pub const fn new(disk: &'static str, directory: &'static str, url: fn(&str) -> String) -> Self {
        Self {
            disk,
            directory,
            url,
            max_files: None,
        }
    }

    /// Refuse more files than this.
    pub const fn max_files(mut self, max: usize) -> Self {
        self.max_files = Some(max);
        self
    }

    /// Stores the new files and puts the field's files in the order the form sent as
    /// `<field>_order`, from the files the record had (`previous`, as stored paths) and the files
    /// the request uploaded as `<field>`. Without an order, uploaded files go after the ones kept;
    /// with neither, the field wasn't touched and the files stay as they are. Only URLs of `previous` files keep a file; any other is ignored.
    ///
    /// # Errors
    ///
    /// A validation error on `<field>_order` when the order can't be read, and on `<field>` for
    /// more files than [`max_files`](Self::max_files), with the words of `R::texts()`. Fails when
    /// a file can't be stored; the files stored before it are deleted again.
    pub async fn sync<R: PanelResource>(
        &self,
        field: &str,
        previous: &[String],
        order: Option<&str>,
        uploads: &[UploadedFile],
    ) -> laravel::Result<Synced> {
        let texts = R::texts();
        let slots = match order {
            Some(order) => match plan(previous, order, uploads.len(), self.url) {
                Ok(slots) => slots,
                Err(()) => invalid!(format!("{field}_order") => texts.files_order),
            },
            // Files without an order, as an API client may send them, go after the ones kept.
            None if !uploads.is_empty() => (0..previous.len())
                .map(Slot::Kept)
                .chain((0..uploads.len()).map(Slot::New))
                .collect(),
            None => {
                return Ok(Synced {
                    paths: previous.to_vec(),
                    changed: false,
                    removed: Vec::new(),
                    added: Vec::new(),
                    disk: self.disk,
                    directory: self.directory,
                });
            }
        };
        if let Some(max) = self.max_files.filter(|max| slots.len() > *max) {
            invalid!(field.to_owned() => texts.too_many_files.replace("{max}", &max.to_string()));
        }
        let mut paths = Vec::with_capacity(slots.len());
        let mut stored = Vec::new();
        for slot in &slots {
            match *slot {
                Slot::Kept(i) => paths.push(previous[i].clone()),
                // A folder of its own keeps the name from the user's computer, so a document's link
                // says what it is, without two files of one name meeting.
                Slot::New(i) => match uploads[i]
                    .store_as(
                        format!(
                            "{}/{}",
                            self.directory.trim_end_matches('/'),
                            laravel::str::random(FOLDER_LENGTH)
                        ),
                        safe_name(uploads[i].client_name(), uploads[i].extension()),
                    )
                    .disk(self.disk)
                    .await
                {
                    Ok(path) => {
                        stored.push(path.clone());
                        paths.push(path);
                    }
                    Err(error) => {
                        delete(self.disk, self.directory, &stored).await;
                        return Err(error);
                    }
                },
            }
        }
        Ok(Synced {
            removed: removed(previous, &slots),
            paths,
            changed: true,
            added: stored,
            disk: self.disk,
            directory: self.directory,
        })
    }

    /// Deletes these files, such as all of a record's in [`PanelResource::deleted`], with the
    /// folder each was stored in. A file that can't be deleted is logged, not an error: the record
    /// is gone either way.
    pub async fn delete_all(&self, paths: &[String]) {
        delete(self.disk, self.directory, paths).await;
    }
}

impl Synced {
    /// Deletes the files the form left out. Call it after the record is saved, so a record that
    /// fails to save still has its files. A file that can't be deleted is logged, not an error:
    /// the record is saved either way.
    pub async fn remove_old(self) {
        delete(self.disk, self.directory, &self.removed).await;
    }

    /// Deletes the files this form stored, when the record they were for isn't saved after all,
    /// such as when another field fails or the save does.
    pub async fn discard(self) {
        delete(self.disk, self.directory, &self.added).await;
    }
}

/// Deletes the files, and the folder of its own each new file was stored in; logs what fails.
async fn delete(disk_name: &str, directory: &str, paths: &[String]) {
    if paths.is_empty() {
        return;
    }
    let disk = match storage::disk(disk_name) {
        Ok(disk) => disk,
        Err(error) => {
            tracing::warn!(disk = disk_name, %error, "files couldn't be deleted");
            return;
        }
    };
    for path in paths {
        let deleted = match own_folder(directory, path) {
            Some(folder) => disk.delete_directory(folder).await,
            None => disk.delete(path).await,
        };
        if let Err(error) = deleted {
            tracing::warn!(disk = disk_name, path = %path, %error, "a file couldn't be deleted");
        }
    }
}

/// The folder `sync` made for this one file, `{directory}/{24 letters and digits}`, if the path is
/// in one. Any other folder may hold other files, so only the file itself is deleted then.
pub(crate) fn own_folder<'a>(directory: &str, path: &'a str) -> Option<&'a str> {
    let directory = directory.trim_end_matches('/');
    let rest = path.strip_prefix(directory)?.strip_prefix('/')?;
    let (segment, file) = rest.split_once('/')?;
    let own = segment.len() == FOLDER_LENGTH
        && segment.bytes().all(|b| b.is_ascii_alphanumeric())
        && !file.is_empty()
        && !file.contains('/');
    own.then(|| &path[..directory.len() + 1 + FOLDER_LENGTH])
}

/// Extensions a file may keep when its bytes show no known type: text served as text.
const PLAIN_TEXT: [&str; 5] = ["txt", "csv", "tsv", "md", "log"];

/// The length of the random folder each new file is stored in.
const FOLDER_LENGTH: usize = 24;

/// The files of `previous` that no kept slot holds, by path, so a path listed twice that is still
/// kept once stays.
pub(crate) fn removed(previous: &[String], slots: &[Slot]) -> Vec<String> {
    let kept: Vec<&String> = slots
        .iter()
        .filter_map(|slot| match slot {
            Slot::Kept(i) => previous.get(*i),
            Slot::New(_) => None,
        })
        .collect();
    let mut removed: Vec<String> = Vec::new();
    for path in previous {
        if !kept.contains(&path) && !removed.contains(path) {
            removed.push(path.clone());
        }
    }
    removed
}

/// A place in the final list: a file the record had (by its index in `previous`), or a new upload
/// (by its index in the request's files).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Slot {
    Kept(usize),
    New(usize),
}

/// A file name made only of ASCII letters, digits, `_` and `-`, from the name a file had on the
/// user's computer, which the user chooses and may be `..`. Its extension is the one `detected`
/// from the file's bytes when there is one, so an image named `x.html` is stored as `x.png`. At
/// most 100 characters.
pub(crate) fn safe_name(client: &str, detected: Option<&str>) -> String {
    let (stem, extension) = match client.rsplit_once('.') {
        Some((stem, ext))
            if !stem.is_empty()
                && !ext.is_empty()
                && ext.len() <= 10
                && ext.chars().all(|c| c.is_ascii_alphanumeric()) =>
        {
            (stem, Some(ext))
        }
        _ => (client, None),
    };
    let mut clean = String::new();
    for c in stem.chars() {
        let c = if c.is_ascii_alphanumeric() || c == '_' {
            c
        } else {
            '-'
        };
        if !(c == '-' && clean.ends_with('-')) {
            clean.push(c);
        }
    }
    let mut clean = clean.trim_matches('-').to_owned();
    if clean.is_empty() {
        clean = "file".into();
    }
    // Without a type found in the bytes, only plain text keeps its extension: anything else, such
    // as `.html` or `.svg`, could run scripts from the app's own address, so it's stored as `.bin`.
    let extension = match detected {
        Some(detected) => Some(detected),
        None => extension.map(|ext| {
            if PLAIN_TEXT
                .iter()
                .any(|plain| plain.eq_ignore_ascii_case(ext))
            {
                ext
            } else {
                "bin"
            }
        }),
    };
    let room = 100 - extension.map_or(0, |e| e.len() + 1);
    clean.truncate(room);
    match extension {
        Some(ext) => format!("{}.{ext}", clean.trim_end_matches('-')),
        None => clean,
    }
}

/// The final list from the order the form sent: a JSON list of texts, each the URL of a file in
/// `previous` or `new:<i>` for the i-th of `uploads` new files. Anything else, and a file or
/// upload named twice, is left out. `Err` when the order isn't a list of texts.
pub(crate) fn plan(
    previous: &[String],
    order: &str,
    uploads: usize,
    url: fn(&str) -> String,
) -> Result<Vec<Slot>, ()> {
    let tokens: Vec<String> = serde_json::from_str(order).map_err(|_| ())?;
    let urls: Vec<String> = previous.iter().map(|p| url(p)).collect();
    let mut slots = Vec::new();
    for token in tokens {
        let slot = match token.strip_prefix("new:") {
            Some(index) => match index.parse::<usize>() {
                Ok(i) if i < uploads => Slot::New(i),
                _ => continue,
            },
            None => match urls.iter().position(|u| *u == token) {
                Some(i) => Slot::Kept(i),
                None => continue,
            },
        };
        if !slots.contains(&slot) {
            slots.push(slot);
        }
    }
    Ok(slots)
}

#[cfg(test)]
mod tests {
    use super::{Slot, own_folder, plan, removed, safe_name};

    fn url(path: &str) -> String {
        format!("/s/{path}")
    }

    fn previous() -> Vec<String> {
        vec!["p/a.jpg".into(), "p/b.jpg".into()]
    }

    #[test]
    fn plan_keeps_the_order_given() {
        assert_eq!(
            plan(
                &previous(),
                r#"["/s/p/b.jpg","new:0","/s/p/a.jpg"]"#,
                1,
                url
            ),
            Ok(vec![Slot::Kept(1), Slot::New(0), Slot::Kept(0)])
        );
    }

    #[test]
    fn plan_ignores_foreign_urls() {
        assert_eq!(
            plan(
                &previous(),
                r#"["/s/other.jpg","p/a.jpg","new:3","new:0","new:0","new:x"]"#,
                1,
                url
            ),
            Ok(vec![Slot::New(0)])
        );
    }

    #[test]
    fn plan_drops_a_kept_file_given_twice() {
        assert_eq!(
            plan(&previous(), r#"["/s/p/a.jpg","/s/p/a.jpg"]"#, 0, url),
            Ok(vec![Slot::Kept(0)])
        );
    }

    #[test]
    fn plan_refuses_what_is_not_a_list_of_text() {
        for order in ["x", "{}", "[1]", ""] {
            assert_eq!(plan(&previous(), order, 0, url), Err(()), "{order}");
        }
        assert_eq!(plan(&previous(), "[]", 0, url), Ok(vec![]));
    }

    #[test]
    fn a_stored_file_keeps_a_safe_form_of_its_name() {
        assert_eq!(
            safe_name("Sertifikat Halal 2026.pdf", Some("pdf")),
            "Sertifikat-Halal-2026.pdf"
        );
        assert_eq!(safe_name("../../etc/passwd", None), "etc-passwd");
        assert_eq!(safe_name("...", None), "file");
        assert_eq!(
            safe_name("kopi—gayo (1).JPG", Some("jpg")),
            "kopi-gayo-1.jpg"
        );
        assert_eq!(safe_name(".env", None), "env");
        let long = format!("{}.pdf", "a".repeat(200));
        let short = safe_name(&long, Some("pdf"));
        assert!(short.len() <= 100 && short.ends_with(".pdf"), "{short}");
    }

    #[test]
    fn a_file_of_no_known_type_keeps_only_a_harmless_extension() {
        // A page or a drawing could run scripts from the app's own address: stored as bytes.
        assert_eq!(safe_name("x.html", None), "x.bin");
        assert_eq!(safe_name("x.HTML", None), "x.bin");
        assert_eq!(safe_name("logo.svg", None), "logo.bin");
        assert_eq!(safe_name("run.js", None), "run.bin");
        // Plain text formats are served as text.
        assert_eq!(safe_name("data.csv", None), "data.csv");
        assert_eq!(safe_name("notes.txt", None), "notes.txt");
        assert_eq!(safe_name("README", None), "README");
    }

    #[test]
    fn a_stored_file_takes_the_extension_of_its_content() {
        // An image named as a page is stored as the image it is.
        assert_eq!(safe_name("x.html", Some("png")), "x.png");
        assert_eq!(safe_name("IMG_1234", Some("jpg")), "IMG_1234.jpg");
        assert_eq!(safe_name("foto.jpeg", Some("jpg")), "foto.jpg");
    }

    #[test]
    fn a_file_is_removed_only_when_no_kept_slot_holds_its_path() {
        let previous: Vec<String> = vec!["p/a.jpg".into(), "p/a.jpg".into(), "p/b.jpg".into()];
        assert_eq!(
            removed(&previous, &[Slot::Kept(0), Slot::New(0)]),
            vec!["p/b.jpg".to_owned()]
        );
        assert_eq!(
            removed(&previous, &[Slot::Kept(2)]),
            vec!["p/a.jpg".to_owned()]
        );
    }

    #[test]
    fn only_a_file_s_own_folder_is_deleted_with_it() {
        let token = "AbCdEfGhIjKlMnOpQrStUv12";
        assert_eq!(
            own_folder("products", &format!("products/{token}/x.png")),
            Some(format!("products/{token}").as_str())
        );
        assert_eq!(
            own_folder("products/", &format!("products/{token}/x.png")),
            Some(format!("products/{token}").as_str())
        );
        // Not a folder of its own: a shared folder, the directory itself, a deeper layout.
        assert_eq!(own_folder("products", "products/documents/x.pdf"), None);
        assert_eq!(own_folder("products", "products/x.png"), None);
        assert_eq!(own_folder("uploads", "uploads/2024/x.png"), None);
        assert_eq!(
            own_folder("products", &format!("products/{token}/deeper/x.png")),
            None
        );
        assert_eq!(
            own_folder("products", &format!("other/{token}/x.png")),
            None
        );
    }

    #[test]
    fn texts() {
        let id = crate::Texts::indonesian("Produk");
        assert_eq!(id.too_many_files, "Paling banyak {max} berkas.");
        assert_eq!(id.files_order, "Urutan berkas tidak terbaca. Coba lagi.");
        let en = crate::Texts::english("Product");
        assert_eq!(en.too_many_files, "At most {max} files.");
        assert_eq!(
            en.files_order,
            "The file order couldn't be read. Try again."
        );
    }
}
