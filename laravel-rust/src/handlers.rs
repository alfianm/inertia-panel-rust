//! The pages and endpoints of a resource, written once for every [`PanelResource`].

use inertia_panel::SelectOption;
use inertia_panel::{
    Action, Color, Flash, FormPage, IndexPage, Method, Modal, Operation, PageInfo, PageMeta,
    Records, Table, ViewPage,
};
use laravel::auth::{Access, Authenticated};
use laravel::axum::extract::Path;
use laravel::db::{Condition, col, is_foreign_key_violation};
use laravel::http::{IntoResponse, Json, Query, Redirect, Request, Response};
use laravel::inertia::{self, Page};
use laravel::model::{Model, ModelNotFound};
use laravel::validation::invalid;
use serde_json::Value;

use crate::actions::{self, fill};
use crate::keys::{keys, parse_key, parse_keys};
use crate::layout;
use crate::options::OptionSearch;
use crate::panel::{Panel, UserOf};
use crate::resource::{KeyOf, PanelResource, is_column, qualified, resource};
use crate::values::{blank_values, edit_values, with_id};

// Every handler takes `Authenticated`, so guests are sent to the login page, then checks
// `Panel::can_access` before it reads anything, a record or the request, and the resource's own
// permission before it shows or changes anything. Forms are validated after those checks, so a
// user who may not submit one learns nothing from it.

pub(crate) async fn index<R: PanelResource>(
    Authenticated(user): Authenticated<UserOf<R>>,
    request: Request,
) -> laravel::Result<Page> {
    allow::<R>(&user, R::can_view_any(&user)).await?;
    let entries = actions::list::<R>();
    let table = table::<R>(&user, &entries).await?;
    let defaults = R::default_query();
    let sortable: Vec<&str> = table
        .columns
        .iter()
        .filter(|c| c.sortable && is_column::<R::Model>(&c.name))
        .map(|c| c.name.as_str())
        .collect();
    let filters: Vec<&str> = table.filters.iter().map(|f| f.name.as_str()).collect();
    let per_page = if table.per_page_options.is_empty() {
        vec![defaults.per_page]
    } else {
        table.per_page_options.clone()
    };
    let fallback = (
        defaults.sort.clone().unwrap_or_default(),
        defaults.direction,
    );

    let q = inertia_panel::Query::from_url(&request.full_url(), defaults)
        .allow_sort(&sortable, (fallback.0.as_str(), fallback.1))
        .allow_per_page(&per_page)
        .allow_filters(&filters);

    let mut query = R::query();
    if !q.search.is_empty() {
        let found = R::SEARCH
            .iter()
            .map(|column| col(qualified::<R::Model>(column)).contains(&q.search))
            .reduce(|any: Condition, next| any | next);
        if let Some(found) = found {
            query = query.filter(found);
        }
    }
    for (name, value) in &q.filters {
        query = R::filter(query, name, value);
    }
    if let Some(sort) = q.sort.as_deref().filter(|s| is_column::<R::Model>(s)) {
        let column = col(qualified::<R::Model>(sort));
        query = if q.is_desc() {
            query.order_by(column.desc())
        } else {
            query.order_by(column)
        };
    }
    // The key last, so rows with the same sort value keep one order across pages.
    let page = query
        .order_by(R::Model::META.key.asc())
        .paginate(q.per_page.into())
        .await?;

    let meta = PageInfo::new(page.total(), page.current_page() as u32, q.per_page);
    let row_actions: Vec<String> = table
        .record_actions
        .iter()
        .map(|a| a.name.clone())
        .collect();
    let mut rows = Vec::with_capacity(page.items().len());
    for model in page.items() {
        rows.push(row::<R>(&user, model, &row_actions, &entries).await?);
    }
    let records = Records::new(rows, meta);

    let resource = resource::<R>()?;
    let texts = R::texts();
    let mut header = PageMeta::new(R::PLURAL_LABEL).current(R::PLURAL_LABEL);
    if R::can_create(&user).await?.allowed() {
        header = header.action(
            Action::new("create")
                .label(&texts.new)
                .color(Color::Primary)
                .icon("plus")
                .url(resource.urls.create.clone().unwrap_or_default()),
        );
    }
    let attention = if crate::attention::counts_wanted(&request) {
        crate::attention::table_attention::<R>(&table).await?
    } else {
        Vec::new()
    };
    let mut index = IndexPage::new(
        resource,
        header,
        table.attention_items(attention),
        q,
        records,
    );
    for widget in R::widgets().await? {
        index = index.widget(widget);
    }

    render::<R>(&request, &user, IndexPage::COMPONENT, index).await
}

pub(crate) async fn create<R: PanelResource>(
    Authenticated(user): Authenticated<UserOf<R>>,
    request: Request,
) -> laravel::Result<Page> {
    allow::<R>(&user, R::can_create(&user)).await?;
    let resource = resource::<R>()?;
    let texts = R::texts();
    let index_url = resource.urls.index.clone();
    let form = R::form(Operation::Create)
        .await?
        .submit_to(Method::Post, &index_url)
        .submit_label(&texts.create)
        .cancel(&texts.cancel, &index_url);
    let values = blank_values(&form);
    let header = PageMeta::new(&texts.new)
        .link(R::PLURAL_LABEL, &index_url)
        .current(&texts.new_crumb);
    let page = FormPage::create(resource, header, form, values);

    render::<R>(&request, &user, page.component(), page).await
}

pub(crate) async fn store<R: PanelResource>(
    Authenticated(user): Authenticated<UserOf<R>>,
    request: Request,
) -> laravel::Result<Redirect> {
    allow::<R>(&user, R::can_create(&user)).await?;
    let input: R::Store = request.validate().await?;
    let model = R::create(&user, input).await?;
    inertia::flash("toast", Flash::success(R::texts().created))?;
    Ok(Redirect::to(resource::<R>()?.view_url(key(&model))))
}

pub(crate) async fn show<R: PanelResource>(
    Authenticated(user): Authenticated<UserOf<R>>,
    Path(id): Path<String>,
    request: Request,
) -> laravel::Result<Page> {
    // Before the record is looked up, so a user who may not use the panel can't tell which exist.
    <R::Panel as Panel>::can_access(&user).await?.authorize()?;
    let model = find::<R>(&id).await?;
    let id = key(&model);
    allow::<R>(&user, R::can_view(&user, &model)).await?;
    let resource = resource::<R>()?;
    let texts = R::texts();
    let title = R::title(&model);
    let mut header = PageMeta::new(&title)
        .link(R::PLURAL_LABEL, &resource.urls.index)
        .current(&title);
    if let Some(subtitle) = R::subtitle(&model) {
        header = header.subtitle(subtitle);
    }
    if R::can_update(&user, &model).await?.allowed() {
        header = header.action(
            Action::new("edit")
                .label(&texts.edit)
                .color(Color::Primary)
                .icon("pencil")
                .url(resource.edit_url(&id)),
        );
    }
    for entry in actions::list::<R>().iter().filter(|e| e.button.on_record) {
        if entry.allowed(&user, &model).await? {
            // Edit stays the one primary button; an action without its own color is gray here.
            let mut action = entry.button.action(&resource.urls.index);
            if action.color.is_none() {
                action = action.color(Color::Gray);
            }
            header = header.action(action);
        }
    }
    if R::can_delete(&user, &model).await?.allowed() {
        header = header.action(delete_action::<R>(&resource.view_url(&id), &texts));
    }
    let record = with_id(
        R::record(&model),
        serde_json::to_value(&id).unwrap_or(Value::Null),
    );
    let page = ViewPage::new(resource, header, R::infolist(), record);

    render::<R>(&request, &user, ViewPage::COMPONENT, page).await
}

pub(crate) async fn edit<R: PanelResource>(
    Authenticated(user): Authenticated<UserOf<R>>,
    Path(id): Path<String>,
    request: Request,
) -> laravel::Result<Page> {
    // Before the record is looked up, so a user who may not use the panel can't tell which exist.
    <R::Panel as Panel>::can_access(&user).await?.authorize()?;
    let model = find::<R>(&id).await?;
    let id = key(&model);
    allow::<R>(&user, R::can_update(&user, &model)).await?;
    let resource = resource::<R>()?;
    let texts = R::texts();
    let title = R::title(&model);
    let view_url = resource.view_url(&id);
    let form = R::form(Operation::Edit)
        .await?
        .submit_to(Method::Put, &view_url)
        .submit_label(&texts.save)
        .cancel(&texts.cancel, &view_url);
    let values = edit_values(&form, &R::record(&model));
    let mut header = PageMeta::new(format!("{} {title}", texts.edit))
        .link(R::PLURAL_LABEL, &resource.urls.index)
        .link(&title, &view_url)
        .current(&texts.edit);
    if let Some(subtitle) = R::subtitle(&model) {
        header = header.subtitle(subtitle);
    }
    if R::can_delete(&user, &model).await?.allowed() {
        header = header.action(delete_action::<R>(&view_url, &texts));
    }
    let page = FormPage::edit(resource, header, form, values);

    render::<R>(&request, &user, page.component(), page).await
}

pub(crate) async fn update<R: PanelResource>(
    Authenticated(user): Authenticated<UserOf<R>>,
    Path(id): Path<String>,
    request: Request,
) -> laravel::Result<Redirect> {
    // Before the record is looked up, so a user who may not use the panel can't tell which exist.
    <R::Panel as Panel>::can_access(&user).await?.authorize()?;
    let model = find::<R>(&id).await?;
    allow::<R>(&user, R::can_update(&user, &model)).await?;
    let input: R::Update = request.validate().await?;
    let model = R::update(&user, model, input).await?;
    inertia::flash("toast", Flash::success(R::texts().updated))?;
    Ok(Redirect::to(resource::<R>()?.view_url(key(&model))))
}

pub(crate) async fn destroy<R: PanelResource>(
    Authenticated(user): Authenticated<UserOf<R>>,
    Path(id): Path<String>,
) -> laravel::Result<Redirect> {
    let texts = R::texts();
    // Before the record is looked up, so a user who may not use the panel can't tell which exist.
    <R::Panel as Panel>::can_access(&user).await?.authorize()?;
    let model = find::<R>(&id).await?;
    allow::<R>(&user, R::can_delete(&user, &model)).await?;
    let deleted = R::query()
        .filter(R::Model::META.key.eq(key(&model)))
        .delete()
        .await;
    match deleted {
        Ok(_) => {
            after_delete::<R>(model).await;
            inertia::flash("toast", Flash::success(texts.deleted))?;
            Ok(Redirect::to(resource::<R>()?.urls.index))
        }
        Err(error) if is_foreign_key_violation(&error) => {
            inertia::flash("toast", Flash::danger(texts.in_use))?;
            Ok(Redirect::back())
        }
        Err(error) => Err(error),
    }
}

/// Table actions without their own URL post `{ action, ids, data }` to `{resource}/actions`.
#[laravel::input]
#[validate(anyone)]
pub(crate) struct RunAction {
    #[validate(required)]
    pub(crate) action: String,
    /// Numbers or text, read as the resource's key type.
    pub(crate) ids: Vec<Value>,
}

pub(crate) async fn actions<R: PanelResource>(
    Authenticated(user): Authenticated<UserOf<R>>,
    request: Request,
) -> laravel::Result<Redirect> {
    let texts = R::texts();
    // Before the request is read, so a user who may not use the panel learns nothing from it.
    <R::Panel as Panel>::can_access(&user).await?.authorize()?;
    let input: RunAction = request.validate().await?;
    let Some(ids) = keys::<KeyOf<R>>(&input.ids).filter(|ids| !ids.is_empty()) else {
        invalid!(ids => texts.invalid_ids)
    };
    match input.action.as_str() {
        "delete" => {
            allow::<R>(&user, R::can_delete_any(&user)).await?;
            let selected = R::query()
                .filter(R::Model::META.key.is_in(ids.iter().cloned()))
                .get()
                .await?;
            for model in &selected {
                if !R::can_delete(&user, model).await?.allowed() {
                    inertia::flash("toast", Flash::danger(texts.denied_many))?;
                    return Ok(Redirect::back());
                }
            }
            let keys: Vec<KeyOf<R>> = selected.iter().map(key).collect();
            match R::query()
                .filter(R::Model::META.key.is_in(keys.iter().cloned()))
                .delete()
                .await
            {
                Ok(deleted) => {
                    for model in selected {
                        after_delete::<R>(model).await;
                    }
                    inertia::flash(
                        "toast",
                        Flash::success(texts.deleted_many.replace("{count}", &deleted.to_string())),
                    )?
                }
                // One statement: when any row is still referenced, none is deleted.
                Err(error) if is_foreign_key_violation(&error) => {
                    inertia::flash("toast", Flash::danger(texts.in_use_many))?
                }
                Err(error) => return Err(error),
            }
        }
        name => {
            let Some(entry) = actions::list::<R>()
                .into_iter()
                .find(|e| e.button.name() == name && !e.button.is_download)
            else {
                invalid!(action => texts.unknown_action)
            };
            let Some(models) = permitted::<R>(&user, &entry, &ids, &texts).await? else {
                return Ok(Redirect::back());
            };
            let ran = entry.run(&request, user, models).await?;
            toast::<R>(&entry, ran, &texts)?;
        }
    }

    Ok(Redirect::back())
}

/// `GET {resource}/actions/{action}?ids[]=1&ids[]=2`: a download action's file, or a redirect back with a
/// toast when it is denied or fails.
pub(crate) async fn download<R: PanelResource>(
    Authenticated(user): Authenticated<UserOf<R>>,
    Path(name): Path<String>,
    Query(query): Query<DownloadQuery>,
    request: Request,
) -> laravel::Result<Response> {
    let texts = R::texts();
    <R::Panel as Panel>::can_access(&user).await?.authorize()?;
    // A plain browser request, which can't show validation errors: a refusal is a toast instead.
    let Some(entry) = actions::list::<R>()
        .into_iter()
        .find(|e| e.button.name() == name && e.button.is_download)
    else {
        return refuse(&texts.unknown_action);
    };
    let Some(ids) = parse_keys::<KeyOf<R>>(&query.ids).filter(|ids| !ids.is_empty()) else {
        return refuse(&texts.invalid_ids);
    };
    let Some(models) = permitted::<R>(&user, &entry, &ids, &texts).await? else {
        return Ok(Redirect::back().into_response());
    };
    match entry.run(&request, user, models).await? {
        actions::Ran::File(download) => Ok(download.into_response()),
        ran => {
            toast::<R>(&entry, ran, &texts)?;
            Ok(Redirect::back().into_response())
        }
    }
}

/// Back to the page the request came from, with a danger toast.
fn refuse(message: &str) -> laravel::Result<Response> {
    inertia::flash("toast", Flash::danger(message))?;
    Ok(Redirect::back().into_response())
}

/// `ids[]=1&ids[]=2`: the records a download is made of, one key each.
#[laravel::query]
pub(crate) struct DownloadQuery {
    #[default]
    ids: Vec<String>,
}

/// Runs the resource's `deleted` hook for a record that is already gone. A hook that fails is
/// logged: the record is deleted either way, and the hooks of the other records still run.
async fn after_delete<R: PanelResource>(model: R::Model) {
    if let Err(error) = R::deleted(model).await {
        tracing::warn!(resource = R::SLUG, %error, "the deleted hook failed");
    }
}

/// The selected records the action may run on, or `None` after a toast when any of them is denied.
async fn permitted<R: PanelResource>(
    user: &UserOf<R>,
    entry: &actions::Entry<R>,
    ids: &[KeyOf<R>],
    texts: &crate::Texts,
) -> laravel::Result<Option<Vec<R::Model>>> {
    // `can_access` was checked by the handler, before it read the request.
    // By key, so a download lists its records in a steady order.
    let models = R::query()
        .filter(R::Model::META.key.is_in(ids.iter().cloned()))
        .order_by(R::Model::META.key.asc())
        .get()
        .await?;
    for model in &models {
        if !entry.allowed(user, model).await? {
            let denied = fill(&texts.action_denied, &[("{action}", &entry.button.label)]);
            inertia::flash("toast", Flash::danger(denied))?;
            return Ok(None);
        }
    }
    Ok(Some(models))
}

/// The toast of an action that ran without a file.
fn toast<R: PanelResource>(
    entry: &actions::Entry<R>,
    ran: actions::Ran,
    texts: &crate::Texts,
) -> laravel::Result<()> {
    let label = &entry.button.label;
    let flash = match ran {
        actions::Ran::Done { count } => {
            let text = entry.button.success.as_ref().unwrap_or(&texts.action_done);
            Flash::success(fill(
                text,
                &[("{action}", label), ("{count}", &count.to_string())],
            ))
        }
        actions::Ran::Stopped {
            done,
            title,
            message,
        } => Flash::danger(fill(
            &texts.action_stopped,
            &[
                ("{action}", label),
                ("{title}", &title),
                ("{message}", &message),
                ("{count}", &done.to_string()),
            ],
        )),
        actions::Ran::Failed(message) => Flash::danger(message),
        actions::Ran::File(_) => return Ok(()),
    };
    inertia::flash("toast", flash)
}

/// `GET {resource}/options?field=..&search=..`: options of a searchable select of the form, for
/// anyone who may open the form or the list.
pub(crate) async fn options<R: PanelResource>(
    Authenticated(user): Authenticated<UserOf<R>>,
    Query(search): Query<OptionSearch>,
) -> laravel::Result<Json<Vec<SelectOption>>> {
    <R::Panel as Panel>::can_access(&user).await?.authorize()?;
    if !R::can_create(&user).await?.allowed() {
        R::can_view_any(&user).await?.authorize()?;
    }
    Ok(Json(R::options(&search.field, &search).await?))
}

/// A page of the resource, with the panel's layout.
async fn render<R: PanelResource>(
    request: &Request,
    user: &UserOf<R>,
    component: &str,
    props: impl serde::Serialize,
) -> laravel::Result<Page> {
    layout::render::<R::Panel>(request, Some(user), component, props).await
}

/// Fails with the denial unless the user may use the panel and `permission` allows the action.
async fn allow<R: PanelResource>(
    user: &UserOf<R>,
    permission: impl Future<Output = laravel::Result<Access>>,
) -> laravel::Result<()> {
    <R::Panel as Panel>::can_access(user).await?.authorize()?;
    permission.await?.authorize()
}

/// A table row: the record, its title for screen readers, and the row actions it may show when
/// the user may not view or edit it.
async fn row<R: PanelResource>(
    user: &UserOf<R>,
    model: &R::Model,
    actions: &[String],
    entries: &[actions::Entry<R>],
) -> laravel::Result<Value> {
    let mut record = with_id(
        R::record(model),
        serde_json::to_value(key(model)).unwrap_or(Value::Null),
    );
    if let Value::Object(fields) = &mut record {
        fields.insert("_title".into(), Value::String(R::title(model)));
        if let Some(tone) = R::tone(model) {
            fields.insert("_tone".into(), serde_json::json!(tone));
        }
    }
    let mut hidden = Vec::new();
    let viewable = R::can_view(user, model).await?.allowed();
    let updatable = R::can_update(user, model).await?.allowed();
    if !viewable {
        hidden.push("view");
    }
    if !updatable {
        hidden.push("edit");
    }
    for entry in entries.iter().filter(|e| e.button.on_record) {
        if !entry
            .allowed_knowing(user, model, viewable, updatable)
            .await?
        {
            hidden.push(entry.button.name());
        }
    }
    if let (false, Value::Object(fields)) = (hidden.is_empty(), &mut record) {
        let shown: Vec<&String> = actions
            .iter()
            .filter(|a| !hidden.contains(&a.as_str()))
            .collect();
        fields.insert("_actions".into(), serde_json::json!(shown));
    }
    Ok(record)
}

/// The resource's table with the view and edit row actions, bulk delete, the resource's own
/// actions and the record link.
async fn table<R: PanelResource>(
    user: &UserOf<R>,
    entries: &[actions::Entry<R>],
) -> laravel::Result<Table> {
    let resource = resource::<R>()?;
    let texts = R::texts();
    let view = resource.urls.view.clone().unwrap_or_default();
    let edit = resource.urls.edit.clone().unwrap_or_default();
    let mut table = R::table()
        .await?
        .record_action(Action::new("view").label(&texts.view).url(&view))
        .record_action(
            Action::new("edit")
                .label(&texts.edit)
                .color(Color::Gray)
                .url(&edit),
        );
    if R::can_delete_any(user).await?.allowed() {
        table = table.bulk_action(
            Action::new("delete")
                .label(&texts.delete_selected)
                .color(Color::Danger)
                .requires_confirmation()
                .modal(delete_modal::<R>(&texts.delete_many_heading, &texts)),
        );
    }
    for entry in entries {
        let action = entry.button.action(&resource.urls.index);
        if entry.button.on_record {
            table = table.record_action(action.clone());
        }
        if entry.button.on_bulk {
            table = table.bulk_action(action);
        }
    }
    if table.record_url.is_none() {
        table = table.record_url(view);
    }
    Ok(table)
}

fn delete_action<R: PanelResource>(url: &str, texts: &crate::Texts) -> Action {
    Action::new("delete")
        .label(&texts.delete)
        .color(Color::Danger)
        .icon("trash")
        .url(url)
        .method(Method::Delete)
        .requires_confirmation()
        .modal(delete_modal::<R>(&texts.delete_one_heading, texts))
}

fn delete_modal<R: PanelResource>(heading: &str, texts: &crate::Texts) -> Modal {
    let modal = Modal::new(heading)
        .submit_label(&texts.delete)
        .submit_color(Color::Danger);
    match R::delete_warning() {
        Some(warning) => modal.description(warning),
        None => modal,
    }
}

/// The record whose key is this segment of the URL, through the resource's own query; a 404 when
/// there is none, as for a segment that isn't a key of the resource's type.
async fn find<R: PanelResource>(id: &str) -> laravel::Result<R::Model> {
    match parse_key::<KeyOf<R>>(id) {
        Some(key) => R::query().find_or_fail(key).await,
        None => Err(ModelNotFound {
            model: R::Model::META.name,
            key: Some(id.to_owned()),
        }
        .into()),
    }
}

fn key<M: Model>(model: &M) -> M::Key {
    M::META.key.get(model).clone()
}
