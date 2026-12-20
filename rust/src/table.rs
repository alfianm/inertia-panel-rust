use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

use crate::action::Action;
use crate::common::{is_false, label_from_name, Align, Color, Format, SelectOption};

/// The list on `admin/resources/index`.
#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Table {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    #[serde(skip_serializing_if = "is_false")]
    pub searchable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_placeholder: Option<String>,
    pub columns: Vec<Column>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub filters: Vec<Filter>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub record_actions: Vec<Action>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub bulk_actions: Vec<Action>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub per_page_options: Vec<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub empty_state: Option<EmptyState>,
    /// Page opened when the first column is clicked. `{id}` is replaced per row.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_url: Option<String>,
    /// "Needs a look": how many records sit under each filter option marked with [`Filter::attention`].
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub attention: Vec<AttentionItem>,
}

impl Table {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn heading(mut self, heading: impl Into<String>) -> Self {
        self.heading = Some(heading.into());
        self
    }

    /// Show the search box, with a placeholder.
    pub fn searchable(mut self, placeholder: impl Into<String>) -> Self {
        self.searchable = true;
        self.search_placeholder = Some(placeholder.into());
        self
    }

    pub fn column(mut self, column: Column) -> Self {
        self.columns.push(column);
        self
    }

    pub fn columns(mut self, columns: impl IntoIterator<Item = Column>) -> Self {
        self.columns.extend(columns);
        self
    }

    pub fn filter(mut self, filter: Filter) -> Self {
        self.filters.push(filter);
        self
    }

    pub fn record_action(mut self, action: Action) -> Self {
        self.record_actions.push(action);
        self
    }

    pub fn bulk_action(mut self, action: Action) -> Self {
        self.bulk_actions.push(action);
        self
    }

    pub fn per_page_options(mut self, options: impl IntoIterator<Item = u32>) -> Self {
        self.per_page_options = options.into_iter().collect();
        self
    }

    pub fn empty_state(
        mut self,
        heading: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        self.empty_state = Some(EmptyState {
            heading: heading.into(),
            description: Some(description.into()),
        });
        self
    }

    pub fn record_url(mut self, url: impl Into<String>) -> Self {
        self.record_url = Some(url.into());
        self
    }

    /// The counts for the "Needs a look" row. The Laravel Rust adapter fills these from [`Filter::attention`].
    pub fn attention_items(mut self, items: impl IntoIterator<Item = AttentionItem>) -> Self {
        self.attention = items.into_iter().collect();
        self
    }
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct EmptyState {
    pub heading: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum ColumnType {
    Text,
    Badge,
    Boolean,
    Toggle,
    /// A thumbnail of the image at the URL in the row.
    Image,
    /// A type rendered by a component the app registered in React (`registerField`, `registerColumn`, `registerEntry`).
    #[serde(untagged)]
    Custom(String),
}

/// One table column. `name` is the key read from each row in `records.data`.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Column {
    pub name: String,
    pub label: String,
    #[serde(rename = "type")]
    pub kind: ColumnType,
    /// Row key shown in smaller text under the value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "is_false")]
    pub avatar: bool,
    /// For an image column: the row key of a color that fills the thumbnail when there's no image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_color: Option<String>,
    #[serde(skip_serializing_if = "is_false")]
    pub sortable: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub toggleable: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub hidden_by_default: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub align: Option<Align>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub colors: BTreeMap<String, Color>,
    /// For toggle columns: `PATCH` endpoint, `{id}` replaced per row. Body: `{ "<name>": bool }`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<Format>,
    /// Settings for a custom component, read from `column.extra`.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub extra: BTreeMap<String, Value>,
}

impl Column {
    fn new(name: impl Into<String>, kind: ColumnType) -> Self {
        let name = name.into();
        Self {
            label: label_from_name(&name),
            name,
            kind,
            description: None,
            avatar: false,
            fallback_color: None,
            sortable: false,
            toggleable: false,
            hidden_by_default: false,
            align: None,
            colors: BTreeMap::new(),
            update_url: None,
            format: None,
            extra: BTreeMap::new(),
        }
    }

    pub fn text(name: impl Into<String>) -> Self {
        Self::new(name, ColumnType::Text)
    }

    pub fn badge(name: impl Into<String>) -> Self {
        Self::new(name, ColumnType::Badge)
    }

    pub fn boolean(name: impl Into<String>) -> Self {
        Self::new(name, ColumnType::Boolean)
    }

    /// A thumbnail of the image whose URL is in the row, such as `/storage/products/kopi.jpg`.
    pub fn image(name: impl Into<String>) -> Self {
        Self::new(name, ColumnType::Image)
    }

    pub fn toggle(name: impl Into<String>, update_url: impl Into<String>) -> Self {
        let mut c = Self::new(name, ColumnType::Toggle);
        c.update_url = Some(update_url.into());
        c
    }

    /// A column of a type the app registered with `registerColumn(kind, Component)`.
    pub fn custom(name: impl Into<String>, kind: impl Into<String>) -> Self {
        Self::new(name, ColumnType::Custom(kind.into()))
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn description(mut self, row_key: impl Into<String>) -> Self {
        self.description = Some(row_key.into());
        self
    }

    /// For an image column: a row without an image shows the color in `row_key`, such as a
    /// product's own color, instead of an empty placeholder.
    pub fn fallback_color(mut self, row_key: impl Into<String>) -> Self {
        self.fallback_color = Some(row_key.into());
        self
    }

    pub fn avatar(mut self) -> Self {
        self.avatar = true;
        self
    }

    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }

    /// The user can hide this column from the column picker.
    pub fn toggleable(mut self) -> Self {
        self.toggleable = true;
        self
    }

    pub fn hidden_by_default(mut self) -> Self {
        self.toggleable = true;
        self.hidden_by_default = true;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = Some(align);
        self
    }

    /// The color of a value: a badge's color, such as `.color("Active", Color::Success)`, or on a
    /// text column the text's color, such as `.color("Habis", Color::Danger)` among stock numbers.
    pub fn color(mut self, value: impl Into<String>, color: Color) -> Self {
        self.colors.insert(value.into(), color);
        self
    }

    /// Show the value as a date, number or amount, for example `.format(Format::date())`.
    pub fn format(mut self, format: Format) -> Self {
        self.format = Some(format);
        self
    }

    /// A setting for a custom component, for example `.extra("currency", "IDR")`.
    pub fn extra(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        self.extra.insert(key.into(), value.into());
        self
    }
}

/// A table filter. The chosen value arrives as `filters[<name>]` in the query string.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Filter {
    pub name: String,
    pub label: String,
    #[serde(rename = "type")]
    #[cfg_attr(feature = "schema", schemars(extend("const" = "select")))]
    pub kind: &'static str,
    pub options: Vec<SelectOption>,
    /// Options worth a look, with their color. Read by the backend to count records; not sent.
    #[serde(skip)]
    pub attention: BTreeMap<String, Color>,
}

impl Filter {
    pub fn select(name: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            label: label_from_name(&name),
            name,
            kind: "select",
            options: Vec::new(),
            attention: BTreeMap::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn options<O: Into<SelectOption>>(mut self, options: impl IntoIterator<Item = O>) -> Self {
        self.options = options.into_iter().map(Into::into).collect();
        self
    }

    /// Mark an option as worth a look, for example `.attention("habis", Color::Danger)`. The list then shows how
    /// many records match it above the table, and the dashboard's attention widget gathers it. A value that is
    /// not one of the options is ignored.
    pub fn attention(mut self, value: impl Into<String>, color: Color) -> Self {
        self.attention.insert(value.into(), color);
        self
    }
}

/// One chip in the "Needs a look" row: a marked filter option and how many records match it.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AttentionItem {
    pub filter: String,
    pub value: String,
    pub label: String,
    pub count: u64,
    pub color: Color,
}

impl AttentionItem {
    pub fn new(
        filter: impl Into<String>,
        value: impl Into<String>,
        label: impl Into<String>,
        count: u64,
        color: Color,
    ) -> Self {
        Self {
            filter: filter.into(),
            value: value.into(),
            label: label.into(),
            count,
            color,
        }
    }
}
