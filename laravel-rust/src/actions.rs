use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use inertia_panel::{Action, Color, Form, Modal, label_from_name};
use laravel::auth::Access;
use laravel::http::Request;
use serde::de::DeserializeOwned;

use crate::panel::{BoxFuture, UserOf};
use crate::resource::PanelResource;

pub use laravel::http::Download;

/// Why an action stopped. [`fail`] gives a message the user sees as a toast; any other error, such
/// as one from the database, fails the request as it would in a handler.
#[derive(Debug)]
pub enum Fail {
    Message(String),
    Error(laravel::Error),
}

impl From<laravel::Error> for Fail {
    fn from(error: laravel::Error) -> Self {
        Self::Error(error)
    }
}

/// Stops the action with a message for the user, such as `Err(fail("Stok tidak cukup"))`.
pub fn fail(message: impl Into<String>) -> Fail {
    Fail::Message(message.into())
}

/// The input of an action without a form.
#[laravel::input]
#[validate(anyone)]
pub struct NoInput {}

/// What the actions endpoint receives: the action, the selected records and the modal's input.
#[laravel::input]
#[validate(anyone)]
struct ActionRequest<I> {
    #[validate(required)]
    action: String,
    /// Read by the handler, as the resource's key type; here only so the input validates.
    ids: Vec<serde_json::Value>,
    /// `present`: without it, a request with no `data` skips the input's rules.
    #[validate(present, nested)]
    data: I,
}

/// The parts of an action the page shows.
#[derive(Clone, Debug)]
pub(crate) struct Button {
    pub(crate) name: String,
    pub(crate) label: String,
    pub(crate) icon: Option<String>,
    pub(crate) color: Option<Color>,
    /// Set by `confirm`: the action asks first, under this heading.
    pub(crate) heading: Option<String>,
    pub(crate) description: Option<String>,
    pub(crate) form: Option<Form>,
    pub(crate) success: Option<String>,
    pub(crate) on_record: bool,
    pub(crate) on_bulk: bool,
    pub(crate) is_download: bool,
    pub(crate) has_work: bool,
}

impl Button {
    pub(crate) fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            label: label_from_name(name),
            icon: None,
            color: None,
            heading: None,
            description: None,
            form: None,
            success: None,
            on_record: true,
            on_bulk: false,
            is_download: false,
            has_work: false,
        }
    }

    /// The action does this work: a download, or work that runs on the records. The last work
    /// given wins, so `.download(..)` then `.each(..)` is an action that runs, not a broken download.
    pub(crate) fn takes_work(&mut self, download: bool) {
        self.has_work = true;
        self.is_download = download;
    }

    /// The action asks for this form first. The work given before is dropped, as it took no input,
    /// and an action with a form is never a download.
    pub(crate) fn takes_form(&mut self, form: Form) {
        self.form = Some(form);
        self.has_work = false;
        self.is_download = false;
    }

    /// Who may run it when the action gives no `can`: a download only reads, so `can_view`;
    /// other work changes records, so `can_update`.
    pub(crate) fn default_permission(&self) -> Permission {
        if self.is_download {
            Permission::View
        } else {
            Permission::Update
        }
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// The button as the page gets it. A download goes to `{index_url}/actions/{name}`; other
    /// actions post to the resource's actions endpoint.
    pub(crate) fn action(&self, index_url: &str) -> Action {
        let mut action = Action::new(&self.name).label(&self.label);
        if let Some(icon) = &self.icon {
            action = action.icon(icon);
        }
        if let Some(color) = self.color {
            action = action.color(color);
        }
        if self.heading.is_some() {
            action = action.requires_confirmation();
        }
        if self.heading.is_some() || self.form.is_some() {
            let mut modal = Modal::new(self.heading.as_deref().unwrap_or(&self.label));
            if let Some(description) = &self.description {
                modal = modal.description(description);
            }
            if let Some(form) = &self.form {
                // Each field's default, so the dialog starts as a create form does and sends
                // every field, touched or not.
                let values = match crate::values::blank_values(form) {
                    serde_json::Value::Object(values) => values,
                    _ => serde_json::Map::new(),
                };
                modal = modal
                    .form(form.clone())
                    .submit_label(&self.label)
                    .values(values);
            }
            action = action.modal(modal);
        }
        if self.is_download {
            action = action
                .url(format!("{index_url}/actions/{}/download", self.name))
                .download();
        }
        action
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Permission {
    View,
    Update,
}

/// `template` with each placeholder replaced by its value, in one pass, so a value that holds a
/// placeholder, such as a record titled "Promo {count}", stays as it is.
pub(crate) fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    'outer: while !rest.is_empty() {
        for (placeholder, value) in values.iter().filter(|(p, _)| !p.is_empty()) {
            if let Some(after) = rest.strip_prefix(placeholder) {
                out.push_str(value);
                rest = after;
                continue 'outer;
            }
        }
        let c = rest.chars().next().unwrap_or_default();
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out
}

/// Panics when an action can't be added: no name, a built-in name, a name already used, or no
/// work to do. These are mistakes in the resource, found the first time its pages load.
pub(crate) fn check(taken: &[String], button: &Button) {
    let name = button.name();
    assert!(!name.is_empty(), "an action needs a name");
    assert!(
        name.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_'),
        "the action name {name:?} may hold only lowercase letters, digits, `-` and `_`, as it is part of URLs"
    );
    assert!(
        !["view", "edit", "delete"].contains(&name),
        "the action name {name:?} is built in; pick another"
    );
    assert!(
        !taken.iter().any(|t| t == name),
        "the action {name:?} is added twice"
    );
    assert!(
        button.has_work,
        "the action {name:?} does nothing; give it `each`, `all` or `download`"
    );
}

type CanFn<R> = Arc<
    dyn Fn(UserOf<R>, <R as PanelResource>::Model) -> BoxFuture<'static, laravel::Result<Access>>
        + Send
        + Sync,
>;
type EachFn<R, I> = Arc<
    dyn Fn(<R as PanelResource>::Model, Arc<I>, UserOf<R>) -> BoxFuture<'static, Result<(), Fail>>
        + Send
        + Sync,
>;
type AllFn<R, I> = Arc<
    dyn Fn(Vec<<R as PanelResource>::Model>, I, UserOf<R>) -> BoxFuture<'static, Result<(), Fail>>
        + Send
        + Sync,
>;
type DownloadFn<R> = Arc<
    dyn Fn(
            Vec<<R as PanelResource>::Model>,
            UserOf<R>,
        ) -> BoxFuture<'static, Result<Download, Fail>>
        + Send
        + Sync,
>;
type RunFn<R> = Arc<
    dyn for<'a> Fn(
            &'a Request,
            UserOf<R>,
            Vec<<R as PanelResource>::Model>,
        ) -> BoxFuture<'a, laravel::Result<Ran>>
        + Send
        + Sync,
>;

enum Work<R: PanelResource, I> {
    Each(EachFn<R, I>),
    All(AllFn<R, I>),
    Download(DownloadFn<R>),
}

/// A custom action of a resource, made with [`PanelResource::action`] and added in
/// [`PanelResource::actions`]:
///
/// ```ignore
/// list.add(
///     Self::action("add-stock")
///         .label("Tambah stok")
///         .form::<AddStock>(Form::fields([Field::number("amount").label("Jumlah")]))
///         .each(|product, input, _| async move { /* ... */ Ok(()) })
///         .bulk(),
/// );
/// ```
///
/// Its button is on every row and on the view page; [`bulk`](Self::bulk) adds it for the selected
/// rows too. It may run for a record when the resource's `can_update` allows, unless
/// [`can`](Self::can) says otherwise.
pub struct ResourceAction<R: PanelResource, I = NoInput> {
    button: Button,
    can: Option<CanFn<R>>,
    work: Option<Work<R, I>>,
    input: PhantomData<fn() -> I>,
}

impl<R: PanelResource> ResourceAction<R, NoInput> {
    /// `name` names the action in URLs and requests; the label comes from it, as `add-stock` →
    /// "Add stock", until [`label`](Self::label).
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            button: Button::new(&name.into()),
            can: None,
            work: None,
            input: PhantomData,
        }
    }

    /// An action that answers with a file, such as an export of the selected rows. It has no form.
    pub fn download<F, Fut>(mut self, work: F) -> Self
    where
        F: Fn(Vec<R::Model>, UserOf<R>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Download, Fail>> + Send + 'static,
    {
        self.button.takes_work(true);
        self.work = Some(Work::Download(Arc::new(move |models, user| {
            Box::pin(work(models, user))
        })));
        self
    }
}

impl<R: PanelResource, I> ResourceAction<R, I>
where
    I: laravel::validation::ValidatesRequest + DeserializeOwned + Send + Sync + 'static,
{
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.button.label = label.into();
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.button.icon = Some(icon.into());
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.button.color = Some(color);
        self
    }

    /// Asks first, under this heading.
    pub fn confirm(mut self, heading: impl Into<String>) -> Self {
        self.button.heading = Some(heading.into());
        self
    }

    /// Text in the dialog, under its heading.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.button.description = Some(text.into());
        self
    }

    /// Fields the user fills in first, validated as `T`, such as a struct with
    /// `#[laravel::input]`. Call it before [`each`](Self::each) or [`all`](Self::all), which then
    /// get a `T`.
    pub fn form<T>(self, form: Form) -> ResourceAction<R, T> {
        let mut button = self.button;
        button.takes_form(form);
        ResourceAction {
            button,
            can: self.can,
            work: None,
            input: PhantomData,
        }
    }

    /// Also offer the action for the selected rows.
    pub fn bulk(mut self) -> Self {
        self.button.on_bulk = true;
        self
    }

    /// Offer the action only for the selected rows, not on each row or the view page.
    pub fn bulk_only(mut self) -> Self {
        self.button.on_record = false;
        self.button.on_bulk = true;
        self
    }

    /// Who may run the action on a record. Without it, the resource's `can_update` decides.
    pub fn can<F, Fut>(mut self, can: F) -> Self
    where
        F: Fn(UserOf<R>, R::Model) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<Access>> + Send + 'static,
    {
        self.can = Some(Arc::new(move |user, model| Box::pin(can(user, model))));
        self
    }

    /// The toast when the action is done; `{count}` is the number of records.
    pub fn success(mut self, text: impl Into<String>) -> Self {
        self.button.success = Some(text.into());
        self
    }

    /// The work, for one record. For selected rows it runs once per record, in turn; a
    /// [`fail`] stops the rest, and the records before it stay changed.
    pub fn each<F, Fut>(mut self, work: F) -> Self
    where
        F: Fn(R::Model, Arc<I>, UserOf<R>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), Fail>> + Send + 'static,
    {
        self.button.takes_work(false);
        self.work = Some(Work::Each(Arc::new(move |model, input, user| {
            Box::pin(work(model, input, user))
        })));
        self
    }

    /// The work, for all the records at once, such as one query or a transaction.
    pub fn all<F, Fut>(mut self, work: F) -> Self
    where
        F: Fn(Vec<R::Model>, I, UserOf<R>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), Fail>> + Send + 'static,
    {
        self.button.takes_work(false);
        self.work = Some(Work::All(Arc::new(move |models, input, user| {
            Box::pin(work(models, input, user))
        })));
        self
    }

    fn into_entry(self) -> Entry<R> {
        let work = self.work;
        let run: RunFn<R> = match work {
            None => Arc::new(|_, _, _| Box::pin(async { Ok(Ran::Failed(String::new())) })),
            Some(Work::Download(work)) => Arc::new(move |_, user, models| {
                let work = work.clone();
                Box::pin(async move {
                    match work(models, user).await {
                        Ok(download) => Ok(Ran::File(download)),
                        Err(Fail::Message(message)) => Ok(Ran::Failed(message)),
                        Err(Fail::Error(error)) => Err(error),
                    }
                })
            }),
            Some(Work::Each(work)) => Arc::new(move |request, user, models| {
                let work = work.clone();
                Box::pin(async move {
                    let body: ActionRequest<I> = request.validate().await?;
                    let input = Arc::new(body.data);
                    let mut done = 0;
                    for model in models {
                        let title = R::title(&model);
                        match work(model, input.clone(), user.clone()).await {
                            Ok(()) => done += 1,
                            Err(Fail::Message(message)) => {
                                return Ok(Ran::Stopped {
                                    done,
                                    title,
                                    message,
                                });
                            }
                            Err(Fail::Error(error)) => return Err(error),
                        }
                    }
                    Ok(Ran::Done { count: done })
                })
            }),
            Some(Work::All(work)) => Arc::new(move |request, user, models| {
                let work = work.clone();
                Box::pin(async move {
                    let body: ActionRequest<I> = request.validate().await?;
                    let count = models.len();
                    match work(models, body.data, user).await {
                        Ok(()) => Ok(Ran::Done { count }),
                        Err(Fail::Message(message)) => Ok(Ran::Failed(message)),
                        Err(Fail::Error(error)) => Err(error),
                    }
                })
            }),
        };
        Entry {
            button: self.button,
            can: self.can,
            run,
        }
    }
}

/// What running an action came to.
pub(crate) enum Ran {
    Done {
        count: usize,
    },
    Stopped {
        done: usize,
        title: String,
        message: String,
    },
    Failed(String),
    File(Download),
}

/// An added action, its input type hidden inside `run`.
pub(crate) struct Entry<R: PanelResource> {
    pub(crate) button: Button,
    can: Option<CanFn<R>>,
    run: RunFn<R>,
}

impl<R: PanelResource> Entry<R> {
    /// May `user` run the action on `model`?
    /// As [`allowed`](Self::allowed), with the answers of `can_view` and `can_update` for this
    /// record already known, as a table row has them: an action without its own `can` asks again.
    pub(crate) async fn allowed_knowing(
        &self,
        user: &UserOf<R>,
        model: &R::Model,
        viewable: bool,
        updatable: bool,
    ) -> laravel::Result<bool> {
        match (&self.can, self.button.default_permission()) {
            (None, Permission::View) => Ok(viewable),
            (None, Permission::Update) => Ok(updatable),
            (Some(_), _) => self.allowed(user, model).await,
        }
    }

    pub(crate) async fn allowed(
        &self,
        user: &UserOf<R>,
        model: &R::Model,
    ) -> laravel::Result<bool> {
        let access = match &self.can {
            Some(can) => can(user.clone(), model.clone()).await?,
            None => match self.button.default_permission() {
                Permission::View => R::can_view(user, model).await?,
                Permission::Update => R::can_update(user, model).await?,
            },
        };
        Ok(access.allowed())
    }

    /// Validates the modal's input from `request` (except for downloads) and runs the work.
    pub(crate) async fn run(
        &self,
        request: &Request,
        user: UserOf<R>,
        models: Vec<R::Model>,
    ) -> laravel::Result<Ran> {
        (self.run)(request, user, models).await
    }
}

/// The custom actions of a resource. See [`PanelResource::actions`].
pub struct Actions<R: PanelResource> {
    entries: Vec<Entry<R>>,
}

impl<R: PanelResource> Actions<R> {
    /// Adds an action. Panics when its name is empty, built in (`view`, `edit`, `delete`) or
    /// already used, or when it has no work.
    pub fn add<I>(&mut self, action: ResourceAction<R, I>) -> &mut Self
    where
        I: laravel::validation::ValidatesRequest + DeserializeOwned + Send + Sync + 'static,
    {
        let taken: Vec<String> = self.entries.iter().map(|e| e.button.name.clone()).collect();
        check(&taken, &action.button);
        self.entries.push(action.into_entry());
        self
    }
}

/// The actions `R` declares, in the order it added them.
pub(crate) fn list<R: PanelResource>() -> Vec<Entry<R>> {
    let mut actions = Actions {
        entries: Vec::new(),
    };
    R::actions(&mut actions);
    actions.entries
}

#[cfg(test)]
mod tests {
    use super::{Button, Permission, check, fill};
    use inertia_panel::{Field, Form};

    fn amount_form() -> Form {
        Form::fields([Field::number("amount")])
    }

    #[test]
    fn a_label_comes_from_the_name() {
        assert_eq!(
            Button::new("add-stock").action("/admin/p").label,
            "Add stock"
        );
    }

    #[test]
    fn confirm_and_form_build_the_modal() {
        let mut button = Button::new("add-stock");
        button.label = "Tambah stok".into();
        button.heading = Some("Yakin?".into());
        button.form = Some(amount_form());
        let action = button.action("/admin/p");
        assert!(action.requires_confirmation);
        let modal = action.modal.expect("modal");
        assert_eq!(modal.heading, "Yakin?");
        assert_eq!(modal.form, Some(amount_form()));
        assert_eq!(modal.submit_label.as_deref(), Some("Tambah stok"));
        assert_eq!(action.url, None);

        let mut button = Button::new("add-stock");
        button.label = "Tambah stok".into();
        button.form = Some(amount_form());
        let action = button.action("/admin/p");
        assert!(!action.requires_confirmation);
        assert_eq!(action.modal.expect("modal").heading, "Tambah stok");
    }

    #[test]
    fn a_confirmation_alone_asks_first() {
        let mut button = Button::new("mark-sold-out");
        button.heading = Some("Tandai habis?".into());
        button.description = Some("Stok menjadi 0.".into());
        let action = button.action("/admin/p");
        assert!(action.requires_confirmation);
        let modal = action.modal.expect("modal");
        assert_eq!(modal.heading, "Tandai habis?");
        assert_eq!(modal.description.as_deref(), Some("Stok menjadi 0."));
        assert_eq!(modal.form, None);
    }

    #[test]
    fn a_plain_action_has_no_dialog() {
        let action = Button::new("archive").action("/admin/p");
        assert!(!action.requires_confirmation);
        assert_eq!(action.modal, None);
        assert!(!action.download);
    }

    #[test]
    fn a_download_action_points_at_its_route() {
        let mut button = Button::new("export");
        button.is_download = true;
        let action = button.action("/admin/p");
        assert_eq!(
            action.url.as_deref(),
            Some("/admin/p/actions/export/download")
        );
        assert!(action.download);
        assert_eq!(action.modal, None);
    }

    #[test]
    fn placement() {
        let button = Button::new("x");
        assert!(button.on_record && !button.on_bulk);
    }

    fn working(name: &str) -> Button {
        let mut button = Button::new(name);
        button.has_work = true;
        button
    }

    #[test]
    #[should_panic(expected = "an action needs a name")]
    fn check_refuses_an_empty_name() {
        check(&[], &working(""));
    }

    #[test]
    #[should_panic(expected = "\"edit\"")]
    fn check_refuses_a_built_in_name() {
        check(&[], &working("edit"));
    }

    #[test]
    #[should_panic(expected = "\"x\" is added twice")]
    fn check_refuses_a_name_twice() {
        check(&["x".to_owned()], &working("x"));
    }

    #[test]
    #[should_panic(expected = "\"x\" does nothing")]
    fn check_refuses_an_action_without_work() {
        check(&[], &Button::new("x"));
    }

    #[test]
    #[should_panic(expected = "letters, digits")]
    fn check_refuses_a_name_that_is_not_a_url_segment() {
        check(&[], &working("Add Stock"));
    }

    #[test]
    #[should_panic(expected = "letters, digits")]
    fn check_refuses_a_slash_in_a_name() {
        check(&[], &working("a/b"));
    }

    #[test]
    fn the_last_work_given_decides_whether_it_downloads() {
        let mut button = Button::new("export");
        button.takes_work(true);
        assert!(button.is_download && button.has_work);
        button.takes_work(false);
        assert!(!button.is_download && button.has_work);
        assert!(!button.action("/admin/p").download);
    }

    #[test]
    fn a_download_needs_view_permission_and_other_work_update() {
        let mut button = Button::new("export");
        button.takes_work(true);
        assert_eq!(button.default_permission(), Permission::View);
        button.takes_work(false);
        assert_eq!(button.default_permission(), Permission::Update);
    }

    #[test]
    fn a_form_dialog_starts_with_its_fields_defaults() {
        let mut button = Button::new("restock");
        button.takes_form(Form::fields([
            Field::number("amount").default_value(1),
            Field::toggle("notify").default_value(true),
            Field::text("note"),
        ]));
        let modal = button.action("/admin/p").modal.expect("modal");
        assert_eq!(
            modal.values.map(serde_json::Value::Object),
            Some(serde_json::json!({ "amount": 1, "notify": true, "note": "" }))
        );
    }

    #[test]
    fn a_form_makes_the_action_no_download() {
        let mut button = Button::new("export");
        button.takes_work(true);
        button.takes_form(Form::fields([Field::number("amount")]));
        assert!(!button.is_download && !button.has_work);
        assert!(button.form.is_some());
    }

    #[test]
    fn an_empty_placeholder_is_skipped() {
        assert_eq!(fill("a{x}b", &[("", "!"), ("{x}", "-")]), "a-b");
    }

    #[test]
    fn a_toast_fills_each_placeholder_once() {
        assert_eq!(
            fill(
                "{action} berhenti di {title}: {count}",
                &[
                    ("{action}", "Tambah stok"),
                    ("{title}", "Promo {count}"),
                    ("{count}", "2")
                ]
            ),
            "Tambah stok berhenti di Promo {count}: 2"
        );
    }

    #[test]
    fn check_accepts_a_new_name() {
        check(&["y".to_owned()], &working("x"));
    }

    #[test]
    fn texts() {
        let id = crate::Texts::indonesian("Produk");
        assert_eq!(id.action_done, "{action}: {count} produk selesai");
        assert_eq!(
            id.action_stopped,
            "{action} berhenti di {title}: {message}. {count} produk sebelumnya sudah selesai."
        );
        assert_eq!(
            id.action_denied,
            "Kamu tidak boleh menjalankan {action} untuk sebagian produk terpilih. Tidak ada yang dijalankan."
        );
        let en = crate::Texts::english("Product");
        assert_eq!(en.action_done, "{action}: done for {count} records");
        assert_eq!(
            en.action_stopped,
            "{action} stopped at {title}: {message}. {count} done before it."
        );
        assert_eq!(
            en.action_denied,
            "You may not run {action} on some of the selected records. Nothing was run."
        );
    }
}
