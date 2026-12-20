use serde::Serialize;
use serde_json::{Map, Value};

use crate::action::Action;
use crate::common::{Color, Format, Span};
use crate::form::Form;
use crate::infolist::Infolist;
use crate::query::Query;
use crate::table::{AttentionItem, Column, Table};

/// Names and URLs of the resource a page belongs to.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Resource {
    pub name: String,
    pub label: String,
    pub plural_label: String,
    pub urls: ResourceUrls,
}

/// `{id}` in `view` and `edit` is replaced by the template.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ResourceUrls {
    pub index: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub create: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edit: Option<String>,
    /// Endpoint (POST) for actions without their own URL. Body: `{ "action": "delete", "ids": [..], "data": {..} }`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<String>,
}

impl Resource {
    /// A resource with the conventional URLs under `base`, for example `/admin/users`:
    /// `base`, `base/create`, `base/{id}`, `base/{id}/edit`, `base/actions`.
    pub fn new(
        name: impl Into<String>,
        label: impl Into<String>,
        plural_label: impl Into<String>,
        base: impl Into<String>,
    ) -> Self {
        let base = base.into();
        Self {
            name: name.into(),
            label: label.into(),
            plural_label: plural_label.into(),
            urls: ResourceUrls {
                create: Some(format!("{base}/create")),
                view: Some(format!("{base}/{{id}}")),
                edit: Some(format!("{base}/{{id}}/edit")),
                actions: Some(format!("{base}/actions")),
                index: base,
            },
        }
    }

    /// The view URL for one record.
    pub fn view_url(&self, id: impl ToString) -> String {
        self.urls
            .view
            .clone()
            .unwrap_or_default()
            .replace("{id}", &crate::encode_uri_component(&id.to_string()))
    }

    /// The edit URL for one record.
    pub fn edit_url(&self, id: impl ToString) -> String {
        self.urls
            .edit
            .clone()
            .unwrap_or_default()
            .replace("{id}", &crate::encode_uri_component(&id.to_string()))
    }
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Breadcrumb {
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Title, breadcrumbs and header buttons of a page. Serialized as `page`.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct PageMeta {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub breadcrumbs: Vec<Breadcrumb>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub header_actions: Vec<Action>,
}

impl PageMeta {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            breadcrumbs: Vec::new(),
            header_actions: Vec::new(),
        }
    }

    pub fn subtitle(mut self, text: impl Into<String>) -> Self {
        self.subtitle = Some(text.into());
        self
    }

    /// A breadcrumb that links somewhere.
    pub fn link(mut self, label: impl Into<String>, url: impl Into<String>) -> Self {
        self.breadcrumbs.push(Breadcrumb {
            label: label.into(),
            url: Some(url.into()),
        });
        self
    }

    /// The last breadcrumb: the current page, without a link.
    pub fn current(mut self, label: impl Into<String>) -> Self {
        self.breadcrumbs.push(Breadcrumb {
            label: label.into(),
            url: None,
        });
        self
    }

    pub fn action(mut self, action: Action) -> Self {
        self.header_actions.push(action);
        self
    }
}

/// A stat card shown above the table.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Widget {
    #[serde(rename = "type")]
    #[cfg_attr(feature = "schema", schemars(extend("const" = "stat")))]
    pub kind: &'static str,
    pub label: String,
    pub value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<Format>,
}

impl Widget {
    pub fn stat(label: impl Into<String>, value: impl ToString) -> Self {
        Self {
            kind: "stat",
            label: label.into(),
            value: value.to_string(),
            description: None,
            color: None,
            icon: None,
            format: None,
        }
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Show the value as a number or amount, for example `.format(Format::money("IDR").decimals(0))`.
    pub fn format(mut self, format: Format) -> Self {
        self.format = Some(format);
        self
    }
}

/// A bar or line chart on the dashboard: one or more series over the same labels.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ChartWidget {
    #[serde(rename = "type")]
    #[cfg_attr(feature = "schema", schemars(extend("const" = "chart")))]
    pub kind: &'static str,
    pub heading: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub chart: ChartType,
    /// One per point, such as the days of the week.
    pub labels: Vec<String>,
    pub datasets: Vec<Dataset>,
    /// How the values are written on the axis and in the tooltips.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<Format>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column_span: Option<Span>,
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum ChartType {
    Bar,
    Line,
}

/// One series of a chart, with a value for each label.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Dataset {
    pub label: String,
    #[cfg_attr(feature = "schema", schemars(with = "Vec<f64>"))]
    pub data: Vec<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
}

impl Dataset {
    pub fn new<V: Into<Value>>(
        label: impl Into<String>,
        data: impl IntoIterator<Item = V>,
    ) -> Self {
        Self {
            label: label.into(),
            data: data.into_iter().map(Into::into).collect(),
            color: None,
        }
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

impl ChartWidget {
    fn new(
        chart: ChartType,
        heading: impl Into<String>,
        labels: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            kind: "chart",
            heading: heading.into(),
            description: None,
            chart,
            labels: labels.into_iter().map(Into::into).collect(),
            datasets: Vec::new(),
            format: None,
            column_span: None,
        }
    }

    pub fn bar(
        heading: impl Into<String>,
        labels: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self::new(ChartType::Bar, heading, labels)
    }

    pub fn line(
        heading: impl Into<String>,
        labels: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self::new(ChartType::Line, heading, labels)
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn dataset(mut self, dataset: Dataset) -> Self {
        self.datasets.push(dataset);
        self
    }

    pub fn format(mut self, format: Format) -> Self {
        self.format = Some(format);
        self
    }

    /// `Span::Full` for the whole width; by default a chart takes half of it on wide screens.
    pub fn span(mut self, span: Span) -> Self {
        self.column_span = Some(span);
        self
    }
}

/// A short list of records on the dashboard, such as the latest orders. Not paginated.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct TableWidget {
    #[serde(rename = "type")]
    #[cfg_attr(feature = "schema", schemars(extend("const" = "table")))]
    pub kind: &'static str,
    pub heading: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub columns: Vec<Column>,
    #[cfg_attr(feature = "schema", schemars(with = "Vec<crate::schema::Row>"))]
    pub rows: Vec<Value>,
    /// Page opened from a row. `{id}` is replaced per row.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_url: Option<String>,
    /// Shown instead of the table when there are no rows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub empty_text: Option<String>,
    /// Buttons beside the heading, such as a link to the full list.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<Action>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column_span: Option<Span>,
}

impl TableWidget {
    pub fn new(heading: impl Into<String>) -> Self {
        Self {
            kind: "table",
            heading: heading.into(),
            description: None,
            columns: Vec::new(),
            rows: Vec::new(),
            record_url: None,
            empty_text: None,
            actions: Vec::new(),
            column_span: None,
        }
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn column(mut self, column: Column) -> Self {
        self.columns.push(column);
        self
    }

    pub fn rows(mut self, rows: impl IntoIterator<Item = Value>) -> Self {
        self.rows.extend(rows);
        self
    }

    pub fn record_url(mut self, url: impl Into<String>) -> Self {
        self.record_url = Some(url.into());
        self
    }

    pub fn empty_text(mut self, text: impl Into<String>) -> Self {
        self.empty_text = Some(text.into());
        self
    }

    pub fn action(mut self, action: Action) -> Self {
        self.actions.push(action);
        self
    }

    /// `Span::Full` for the whole width; by default a table takes half of it on wide screens.
    pub fn span(mut self, span: Span) -> Self {
        self.column_span = Some(span);
        self
    }
}

/// One line of the dashboard's "Needs a look" card: an attention item and the filtered list it opens.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AttentionEntry {
    /// The resource's plural label, such as "Produk".
    pub resource: String,
    /// The resource's list with the filter applied, such as `/admin/products?filters[stok]=habis`.
    pub url: String,
    #[serde(flatten)]
    pub item: AttentionItem,
}

/// "Needs a look" on the dashboard: the attention items of every resource in one card. An empty list shows
/// "All clear". Stats next to it share its row.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AttentionWidget {
    #[serde(rename = "type")]
    #[cfg_attr(feature = "schema", schemars(extend("const" = "attention")))]
    pub kind: &'static str,
    pub heading: String,
    pub items: Vec<AttentionEntry>,
}

impl AttentionWidget {
    pub fn new(heading: impl Into<String>) -> Self {
        Self {
            kind: "attention",
            heading: heading.into(),
            items: Vec::new(),
        }
    }

    pub fn items(mut self, items: impl IntoIterator<Item = AttentionEntry>) -> Self {
        self.items = items.into_iter().collect();
        self
    }
}

/// One widget on `admin/dashboard`. Stats next to each other share a row.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(untagged)]
pub enum DashboardWidget {
    Stat(Widget),
    Chart(ChartWidget),
    Table(TableWidget),
    Attention(AttentionWidget),
}

impl DashboardWidget {
    /// An empty "Needs a look" card. The Laravel Rust adapter fills it from the panel's resources.
    pub fn attention(heading: impl Into<String>) -> Self {
        Self::Attention(AttentionWidget::new(heading))
    }
}

impl From<AttentionWidget> for DashboardWidget {
    fn from(widget: AttentionWidget) -> Self {
        Self::Attention(widget)
    }
}

impl From<Widget> for DashboardWidget {
    fn from(widget: Widget) -> Self {
        Self::Stat(widget)
    }
}

impl From<ChartWidget> for DashboardWidget {
    fn from(widget: ChartWidget) -> Self {
        Self::Chart(widget)
    }
}

impl From<TableWidget> for DashboardWidget {
    fn from(widget: TableWidget) -> Self {
        Self::Table(widget)
    }
}

/// Props for `admin/dashboard`: the panel's home page, its title and then the widgets.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct DashboardPage {
    pub page: PageMeta,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub widgets: Vec<DashboardWidget>,
}

impl DashboardPage {
    pub const COMPONENT: &'static str = "admin/dashboard";

    pub fn new(page: PageMeta) -> Self {
        Self {
            page,
            widgets: Vec::new(),
        }
    }

    pub fn widget(mut self, widget: impl Into<DashboardWidget>) -> Self {
        self.widgets.push(widget.into());
        self
    }

    pub fn widgets(mut self, widgets: impl IntoIterator<Item = DashboardWidget>) -> Self {
        self.widgets.extend(widgets);
        self
    }

    pub fn component(&self) -> &'static str {
        Self::COMPONENT
    }
}

/// Pagination numbers for `records.meta`.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct PageInfo {
    pub total: u64,
    pub from: u64,
    pub to: u64,
    pub page: u32,
    pub last_page: u32,
    pub per_page: u32,
}

impl PageInfo {
    /// Works out `from`, `to` and `last_page`. A page past the end is clamped to the last one.
    pub fn new(total: u64, page: u32, per_page: u32) -> Self {
        let per_page = per_page.max(1);
        let last_page = total.div_ceil(per_page as u64).max(1) as u32;
        let page = page.clamp(1, last_page);
        let from = if total == 0 {
            0
        } else {
            (page as u64 - 1) * per_page as u64 + 1
        };
        let to = (page as u64 * per_page as u64).min(total);
        Self {
            total,
            from,
            to,
            page,
            last_page,
            per_page,
        }
    }

    /// Offset for a database query (`OFFSET`).
    pub fn offset(&self) -> u64 {
        (self.page as u64 - 1) * self.per_page as u64
    }
}

/// The rows of the current page plus pagination numbers.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Records {
    #[cfg_attr(feature = "schema", schemars(with = "Vec<crate::schema::Row>"))]
    pub data: Vec<Value>,
    pub meta: PageInfo,
}

impl Records {
    pub fn new(data: Vec<Value>, meta: PageInfo) -> Self {
        Self { data, meta }
    }

    /// Paginate rows that are already in memory, filtered and sorted.
    pub fn from_rows(rows: Vec<Value>, page: u32, per_page: u32) -> Self {
        let meta = PageInfo::new(rows.len() as u64, page, per_page);
        let data = rows
            .into_iter()
            .skip(meta.offset() as usize)
            .take(meta.per_page as usize)
            .collect();
        Self { data, meta }
    }
}

/// Props for `admin/resources/index`.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct IndexPage {
    pub resource: Resource,
    pub page: PageMeta,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub widgets: Vec<Widget>,
    pub table: Table,
    pub query: Query,
    pub records: Records,
}

impl IndexPage {
    pub const COMPONENT: &'static str = "admin/resources/index";

    pub fn new(
        resource: Resource,
        page: PageMeta,
        table: Table,
        query: Query,
        records: Records,
    ) -> Self {
        let mut query = query;
        query.page = records.meta.page;
        query.per_page = records.meta.per_page;
        Self {
            resource,
            page,
            widgets: Vec::new(),
            table,
            query,
            records,
        }
    }

    pub fn widget(mut self, widget: Widget) -> Self {
        self.widgets.push(widget);
        self
    }

    pub fn component(&self) -> &'static str {
        Self::COMPONENT
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Create,
    Edit,
}

/// Props for `admin/resources/create` and `admin/resources/edit`.
/// Validation errors travel separately, in Inertia's shared `errors` prop.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct FormPage {
    #[serde(skip)]
    pub operation: Operation,
    pub resource: Resource,
    pub page: PageMeta,
    pub form: Form,
    pub values: Map<String, Value>,
}

impl FormPage {
    pub fn create(resource: Resource, page: PageMeta, form: Form, values: Value) -> Self {
        Self::new(Operation::Create, resource, page, form, values)
    }

    pub fn edit(resource: Resource, page: PageMeta, form: Form, values: Value) -> Self {
        Self::new(Operation::Edit, resource, page, form, values)
    }

    fn new(
        operation: Operation,
        resource: Resource,
        page: PageMeta,
        form: Form,
        values: Value,
    ) -> Self {
        let values = match values {
            Value::Object(map) => map,
            _ => Map::new(),
        };
        Self {
            operation,
            resource,
            page,
            form,
            values,
        }
    }

    pub fn component(&self) -> &'static str {
        match self.operation {
            Operation::Create => "admin/resources/create",
            Operation::Edit => "admin/resources/edit",
        }
    }
}

/// Props for `admin/resources/view`.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ViewPage {
    pub resource: Resource,
    pub page: PageMeta,
    pub infolist: Infolist,
    #[cfg_attr(feature = "schema", schemars(with = "crate::schema::Row"))]
    pub record: Value,
}

impl ViewPage {
    pub const COMPONENT: &'static str = "admin/resources/view";

    pub fn new(resource: Resource, page: PageMeta, infolist: Infolist, record: Value) -> Self {
        Self {
            resource,
            page,
            infolist,
            record,
        }
    }

    pub fn component(&self) -> &'static str {
        Self::COMPONENT
    }
}

/// Props for `admin/auth/login`: a form in a card under the panel's brand, without the sidebar.
/// The brand comes from the shared `panel` prop, and errors from Inertia's shared `errors`.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct LoginPage {
    pub heading: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub form: Form,
    pub values: Map<String, Value>,
}

impl LoginPage {
    pub const COMPONENT: &'static str = "admin/auth/login";

    pub fn new(heading: impl Into<String>, form: Form, values: Value) -> Self {
        let values = match values {
            Value::Object(map) => map,
            _ => Map::new(),
        };
        Self {
            heading: heading.into(),
            description: None,
            form,
            values,
        }
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn component(&self) -> &'static str {
        Self::COMPONENT
    }
}

#[cfg(test)]
mod tests {
    use super::Resource;

    #[test]
    fn record_urls_escape_the_key_as_one_path_segment() {
        let r = Resource::new("tags", "Tag", "Tags", "/admin/tags");
        assert_eq!(r.view_url(12), "/admin/tags/12");
        assert_eq!(
            r.view_url("01a25e88-2db3-7797-a071-236db9bb21b1"),
            "/admin/tags/01a25e88-2db3-7797-a071-236db9bb21b1"
        );
        assert_eq!(r.view_url("KAOS/M #1"), "/admin/tags/KAOS%2FM%20%231");
        assert_eq!(r.edit_url("a?b&c"), "/admin/tags/a%3Fb%26c/edit");
        assert_eq!(r.view_url("kopi—gayo"), "/admin/tags/kopi%E2%80%94gayo");
        // One rule for every URL the crates build: only letters, digits and -_.~ stay as they are.
        assert_eq!(r.view_url("a!(b)*'"), "/admin/tags/a%21%28b%29%2A%27");
        assert_eq!(
            crate::encode_uri_component("tags[0] & co"),
            "tags%5B0%5D%20%26%20co"
        );
    }
}
