//! # inertia-panel
//!
//! Build the props for the Inertia Panel admin pages from Rust.
//!
//! The React package renders these page components:
//!
//! | Component                | Props type    |
//! |--------------------------|---------------|
//! | `admin/resources/index`  | [`IndexPage`] |
//! | `admin/resources/create` | [`FormPage`]  |
//! | `admin/resources/edit`   | [`FormPage`]  |
//! | `admin/resources/view`   | [`ViewPage`]  |
//! | `admin/dashboard`        | [`DashboardPage`] |
//! | `admin/auth/login`       | [`LoginPage`] |
//!
//! Every type here implements `serde::Serialize`, so a page can be handed
//! straight to an Inertia adapter. With Laravel Rust:
//!
//! ```ignore
//! use laravel::inertia::{self, Page};
//!
//! pub async fn index(request: Request) -> laravel::Result<Page> {
//!     let page = users::index_page(&request).await?; // returns inertia_panel::IndexPage
//!     Ok(inertia::render(page.component(), page))
//! }
//! ```
//!
//! The crate has no dependency on any web framework: it only builds JSON.

mod action;
mod common;
mod form;
mod infolist;
mod page;
mod panel;
mod query;
#[cfg(feature = "schema")]
pub mod schema;
mod table;

pub use action::{Action, Modal};
pub use common::{
    encode_uri_component, label_from_name, Align, Color, DateStyle, Format, FormatType, Method,
    SelectOption, Span,
};
pub use form::{Field, FieldType, Form, Section};
pub use infolist::{Entry, EntryType, InfoSection, Infolist};
pub use page::{
    AttentionEntry, AttentionWidget, Breadcrumb, ChartType, ChartWidget, DashboardPage,
    DashboardWidget, Dataset, FormPage, IndexPage, LoginPage, Operation, PageInfo, PageMeta,
    Records, Resource, ResourceUrls, TableWidget, ViewPage, Widget,
};
pub use panel::{Brand, Flash, FlashType, MenuItem, NavGroup, NavItem, Panel};
pub use query::{Direction, Query};
pub use table::{AttentionItem, Column, ColumnType, EmptyState, Filter, Table};

/// Everything you usually need, in one import.
pub mod prelude {
    pub use crate::{
        Action, Align, AttentionEntry, AttentionItem, AttentionWidget, Breadcrumb, ChartWidget,
        Color, Column, DashboardPage, DashboardWidget, Dataset, DateStyle, Direction, EmptyState,
        Entry, Field, Filter, Flash, FlashType, Form, FormPage, Format, IndexPage, InfoSection,
        Infolist, LoginPage, MenuItem, Method, Modal, NavGroup, NavItem, Operation, PageInfo,
        PageMeta, Panel, Query, Records, Resource, ResourceUrls, Section, SelectOption, Span,
        Table, TableWidget, ViewPage, Widget,
    };
}
