//! # inertia-panel-laravel
//!
//! Admin panels for Laravel Rust, rendered by the Inertia Panel React pages. A panel is one
//! [`Panel`] impl: who may sign in, its resources and its dashboard. A resource is one
//! [`PanelResource`] impl: its table, form, infolist and how a record is created and updated.
//! [`PanelProvider`] then registers the login page, the dashboard and every resource's list,
//! create, view, edit and delete pages, and builds the navigation from the resources.
//!
//! ```ignore
//! use inertia_panel_laravel::{Panel, PanelProvider, PanelResource, Resources};
//!
//! pub struct Admin;
//!
//! impl Panel for Admin {
//!     type User = User;
//!     const PATH: &'static str = "/admin";
//!
//!     async fn can_access(user: &User) -> laravel::Result<Access> { Ok(user.is_admin.into()) }
//!     fn resources(resources: &mut Resources<Self>) { resources.add::<UserResource>(); }
//! }
//!
//! pub struct UserResource;
//!
//! impl PanelResource for UserResource {
//!     type Panel = Admin;
//!     type Model = User;
//!     type Store = StoreUser;
//!     type Update = UpdateUser;
//!
//!     const SLUG: &'static str = "users";
//!     const LABEL: &'static str = "User";
//!     const PLURAL_LABEL: &'static str = "Users";
//!     const SEARCH: &'static [&'static str] = &["name", "email"];
//!
//!     fn query() -> Builder<User> { User::query() }
//!     async fn table() -> laravel::Result<Table> { /* columns and filters */ }
//!     async fn form(op: Operation) -> laravel::Result<Form> { /* fields */ }
//!     fn infolist() -> Infolist { /* entries */ }
//!     fn title(user: &User) -> String { user.name.clone() }
//!     async fn create(_: &User, input: StoreUser) -> laravel::Result<User> { /* create!(..) */ }
//!     async fn update(_: &User, user: User, input: UpdateUser) -> laravel::Result<User> { /* update!(..) */ }
//! }
//!
//! // src/app.rs
//! Application::configure().with_providers(|providers| {
//!     providers.add(PanelProvider::<Admin>::new());
//! })
//! ```

mod actions;
mod attention;
mod auth;
mod files;
mod handlers;
mod keys;
mod layout;
mod options;
mod panel;
mod provider;
mod resource;
mod texts;
mod values;

pub use actions::{Actions, Download, Fail, NoInput, ResourceAction, fail};
pub use auth::{Authenticate, Login, login_url, logout_url, routes};
pub use files::{StoredFiles, Synced};
pub use layout::dashboard_url;
pub use options::{OPTIONS_LIMIT, OptionSearch, options_url};
pub use panel::{Panel, Resources, UserOf};
pub use provider::PanelProvider;
pub use resource::{KeyOf, PanelResource, nav_item, url};
pub use texts::{LoginTexts, PanelTexts, Texts};
pub use values::{blank_values, edit_values};
