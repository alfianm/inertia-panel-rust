use inertia_panel::{
    Color, Form, Infolist, NavItem, Operation, Resource, SelectOption, Table, Widget,
};
use laravel::auth::Access;
use laravel::db::{Builder, col};
use laravel::http::middleware::LimitUploads;
use laravel::model::Model;
use laravel::routing::{RouteModel, Router};
use laravel::validation::ValidatesRequest;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use std::str::FromStr;

use crate::actions::{Actions, ResourceAction};
use crate::handlers;
use crate::options::OptionSearch;
use crate::panel::{Panel, UserOf};
use crate::texts::Texts;

/// A model in the admin panel: how its table, form and view page look, how a record is created
/// and updated, and who may do what with it. Added to [`Panel::resources`], it gets its pages and
/// its link in the navigation.
pub trait PanelResource: Send + Sync + 'static {
    /// The panel the resource belongs to, which says who may sign in.
    type Panel: Panel;
    /// Any key laravel-rust supports: integers, `Uuid`, `Ulid`, `String`.
    type Model: Model<Key: FromStr> + RouteModel + Serialize;
    /// Validated input of the create form.
    type Store: ValidatesRequest + DeserializeOwned + Send + 'static;
    /// Validated input of the edit form.
    type Update: ValidatesRequest + DeserializeOwned + Send + 'static;

    /// The URL segment, such as `users` for `/admin/users`.
    const SLUG: &'static str;
    const LABEL: &'static str;
    const PLURAL_LABEL: &'static str;
    /// Columns the search box looks in.
    const SEARCH: &'static [&'static str] = &[];
    /// The icon beside the resource in the navigation, such as `users`.
    const ICON: Option<&'static str> = None;
    /// The largest create or edit form, files included, in megabytes; a larger one fails with
    /// `413`. Raise it for forms with many files: up to 8 photos of 2 MB and 5 documents of 5 MB
    /// need about 41.
    const MAX_UPLOAD_MEGABYTES: usize = 16;
    /// The navigation group the resource is listed under, such as `Shop`. Resources without one
    /// come first, under the dashboard.
    const GROUP: Option<&'static str> = None;

    /// Every query of the resource starts here, such as `User::query()`. The view, edit, update
    /// and delete pages find their record through it too, so its relations and scopes apply there.
    fn query() -> Builder<Self::Model>;

    /// Columns, filters and layout. View, edit and bulk delete are added for you.
    /// It may read the database, such as the options of a filter.
    fn table() -> impl Future<Output = laravel::Result<Table>> + Send;

    /// Sort and page size before the user picks their own.
    fn default_query() -> inertia_panel::Query {
        inertia_panel::Query::new().per_page(10)
    }

    /// Fields only. Where the form is sent, and its buttons, are added for you.
    /// It may read the database, such as the options of a select.
    fn form(op: Operation) -> impl Future<Output = laravel::Result<Form>> + Send;

    fn infolist() -> Infolist;

    /// The row a record becomes in the table and on the view page.
    fn record(model: &Self::Model) -> Value {
        serde_json::to_value(model).unwrap_or(Value::Null)
    }

    /// The record's name in titles and breadcrumbs.
    fn title(model: &Self::Model) -> String;

    fn subtitle(_model: &Self::Model) -> Option<String> {
        None
    }

    /// A colored line beside the record's row in the table, such as `Color::Danger` for a product
    /// that is sold out. Use the colors of the filter options marked for attention, so the rows
    /// the "Needs a look" chips count stand out.
    fn tone(_model: &Self::Model) -> Option<Color> {
        None
    }

    /// Applies one filter from the table. By default the value must equal the text column of that
    /// name; override it for other columns, such as numbers or a yes/no choice.
    fn filter(query: Builder<Self::Model>, name: &str, value: &str) -> Builder<Self::Model> {
        if is_column::<Self::Model>(name) {
            query.filter(col(qualified::<Self::Model>(name)).eq(value.to_owned()))
        } else {
            query
        }
    }

    /// Buttons of your own on the rows, the selected rows and the view page, such as
    /// `list.add(Self::action("add-stock")...)`. See [`ResourceAction`].
    fn actions(_list: &mut Actions<Self>)
    where
        Self: Sized,
    {
    }

    /// A new action of this resource, for [`actions`](Self::actions). The same as
    /// `ResourceAction::<Self>::new(name)`; it tells the compiler which resource the action's
    /// closures get records of.
    fn action(name: &str) -> ResourceAction<Self>
    where
        Self: Sized,
    {
        ResourceAction::new(name)
    }

    fn widgets() -> impl Future<Output = laravel::Result<Vec<Widget>>> + Send {
        async { Ok(Vec::new()) }
    }

    /// Options of the form's searchable selects whose [`options_url`](crate::options_url) points
    /// here, such as the categories matching what the user typed. See [`OptionSearch::models`].
    fn options(
        _field: &str,
        _search: &OptionSearch,
    ) -> impl Future<Output = laravel::Result<Vec<SelectOption>>> + Send {
        async { Ok(Vec::new()) }
    }

    /// Saves a new record from the create form. `user` is the one signed in.
    fn create(
        user: &UserOf<Self>,
        input: Self::Store,
    ) -> impl Future<Output = laravel::Result<Self::Model>> + Send;

    /// Saves the edit form. `user` is the one signed in.
    fn update(
        user: &UserOf<Self>,
        model: Self::Model,
        input: Self::Update,
    ) -> impl Future<Output = laravel::Result<Self::Model>> + Send;

    /// Runs after a record is deleted, alone or in bulk, such as to delete its stored files. An
    /// error is logged, not shown: the record is gone either way, and in bulk the other records'
    /// hooks still run.
    fn deleted(_model: Self::Model) -> impl Future<Output = laravel::Result<()>> + Send {
        async { Ok(()) }
    }

    /// What the delete dialogs say about losing a record, such as "Deleted users can't sign in again."
    fn delete_warning() -> Option<&'static str> {
        None
    }

    /// Words on buttons, titles and toasts, in the panel's [`LOCALE`](Panel::LOCALE).
    fn texts() -> Texts {
        Texts::for_locale(<Self::Panel as Panel>::LOCALE, Self::LABEL)
    }

    // Who may do what. Each check runs after `Panel::can_access`, and allows by default. A denied
    // action's button is hidden, and its URL answers with the denial: a 403 with its message, or
    // a 404 from `Access::deny_as_not_found()`. Policy methods can be called from here directly.

    /// Open the list.
    fn can_view_any(_user: &UserOf<Self>) -> impl Future<Output = laravel::Result<Access>> + Send {
        async { Ok(Access::allow()) }
    }

    fn can_view(
        _user: &UserOf<Self>,
        _model: &Self::Model,
    ) -> impl Future<Output = laravel::Result<Access>> + Send {
        async { Ok(Access::allow()) }
    }

    fn can_create(_user: &UserOf<Self>) -> impl Future<Output = laravel::Result<Access>> + Send {
        async { Ok(Access::allow()) }
    }

    fn can_update(
        _user: &UserOf<Self>,
        _model: &Self::Model,
    ) -> impl Future<Output = laravel::Result<Access>> + Send {
        async { Ok(Access::allow()) }
    }

    fn can_delete(
        _user: &UserOf<Self>,
        _model: &Self::Model,
    ) -> impl Future<Output = laravel::Result<Access>> + Send {
        async { Ok(Access::allow()) }
    }

    /// Offer bulk delete. Each selected record must still pass [`can_delete`](Self::can_delete).
    fn can_delete_any(
        _user: &UserOf<Self>,
    ) -> impl Future<Output = laravel::Result<Access>> + Send {
        async { Ok(Access::allow()) }
    }
}

/// The type of a resource's record keys, such as `i64` or `Uuid`.
pub type KeyOf<R> = <<R as PanelResource>::Model as Model>::Key;

/// The resource's routes, relative to the panel: index, create, store, show, edit, update,
/// destroy, the action endpoint, the download actions and the options of its searchable selects.
pub(crate) fn routes<R: PanelResource>(route: &mut Router) {
    let base = format!("/{}", R::SLUG);
    // `{product:id}`: the panel finds records by key, even when the model's route key is a slug.
    let item = format!(
        "{base}/{{{}:{}}}",
        <R::Model as RouteModel>::PARAMETER,
        R::Model::META.key.name()
    );
    route.get(&base, handlers::index::<R>);
    route.get(&format!("{base}/create"), handlers::create::<R>);
    // Builds the resource's actions once, so a mistake in one (a name used twice, no work) stops
    // the app as it starts, not the first time a page opens.
    drop(crate::actions::list::<R>());
    let uploads = LimitUploads::megabytes(R::MAX_UPLOAD_MEGABYTES);
    route.post(&base, handlers::store::<R>).middleware(uploads);
    // A record's routes are `{base}/{id}` and `{base}/{id}/edit`. The fixed GET routes below have
    // three parts, so a record keyed `options` or `actions` is still reached; only `create` isn't.
    // (`POST {base}/actions` meets no record route: records are changed with PUT.)
    route.post(&format!("{base}/actions"), handlers::actions::<R>);
    route.get(
        &format!("{base}/actions/{{action}}/download"),
        handlers::download::<R>,
    );
    route.get(&format!("{base}/options/search"), handlers::options::<R>);
    route.get(&item, handlers::show::<R>);
    route.get(&format!("{item}/edit"), handlers::edit::<R>);
    route.put(&item, handlers::update::<R>).middleware(uploads);
    route.delete(&item, handlers::destroy::<R>);
}

/// The path of the resource's list page, such as `/admin/users`.
///
/// # Errors
///
/// Fails when the resource's routes aren't registered.
pub fn url<R: PanelResource>() -> laravel::Result<String> {
    let url = laravel::url::route(handlers::index::<R>, ())?;
    Ok(path(&url).to_owned())
}

/// The resource's navigation link, active while `current_path` is one of its pages. The panel's
/// navigation is built from these; call it for a link of your own.
///
/// # Errors
///
/// Fails when the resource's routes aren't registered.
pub fn nav_item<R: PanelResource>(current_path: &str) -> laravel::Result<NavItem> {
    let url = url::<R>()?;
    let active = current_path
        .strip_prefix(url.as_str())
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
    let item = NavItem::new(R::PLURAL_LABEL, &url).active(active);
    Ok(match R::ICON {
        Some(icon) => item.icon(icon),
        None => item,
    })
}

pub(crate) fn resource<R: PanelResource>() -> laravel::Result<Resource> {
    Ok(Resource::new(
        R::SLUG,
        R::LABEL,
        R::PLURAL_LABEL,
        url::<R>()?,
    ))
}

pub(crate) fn is_column<M: Model>(name: &str) -> bool {
    M::META.columns.iter().any(|field| field.name == name)
}

pub(crate) fn qualified<M: Model>(column: &str) -> String {
    format!("{}.{column}", M::META.table)
}

/// `http://localhost/admin/users` → `/admin/users`, so links stay on whatever host serves the page.
pub(crate) fn path(url: &str) -> &str {
    url.split_once("://")
        .and_then(|(_, rest)| rest.find('/').map(|slash| &rest[slash..]))
        .unwrap_or(url)
}

#[cfg(test)]
mod tests {
    use super::path;

    #[test]
    fn path_drops_the_origin() {
        assert_eq!(path("http://localhost:8000/admin/users"), "/admin/users");
        assert_eq!(path("https://example.com/panel"), "/panel");
        assert_eq!(path("/admin/users"), "/admin/users");
    }
}
