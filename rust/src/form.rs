use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

use crate::common::{is_false, label_from_name, Method, SelectOption, Span};

/// A form: on `admin/resources/create` and `edit`, or inside an action modal.
#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Form {
    /// Grid columns for the sections. Sections span some of them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<u8>,
    pub sections: Vec<Section>,
    /// Where the form is sent. Not needed inside a modal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<Method>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub submit_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_url: Option<String>,
}

impl Form {
    pub fn new() -> Self {
        Self::default()
    }

    /// A form with one untitled section holding these fields.
    pub fn fields(fields: impl IntoIterator<Item = Field>) -> Self {
        Self {
            sections: vec![Section::new().fields(fields)],
            ..Self::default()
        }
    }

    pub fn columns(mut self, columns: u8) -> Self {
        self.columns = Some(columns);
        self
    }

    pub fn section(mut self, section: Section) -> Self {
        self.sections.push(section);
        self
    }

    /// Send the form to `url` with `method`.
    pub fn submit_to(mut self, method: Method, url: impl Into<String>) -> Self {
        self.method = Some(method);
        self.action = Some(url.into());
        self
    }

    pub fn submit_label(mut self, label: impl Into<String>) -> Self {
        self.submit_label = Some(label.into());
        self
    }

    pub fn cancel(mut self, label: impl Into<String>, url: impl Into<String>) -> Self {
        self.cancel_label = Some(label.into());
        self.cancel_url = Some(url.into());
        self
    }
}

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Section {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column_span: Option<Span>,
    pub fields: Vec<Field>,
}

impl Section {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn heading(mut self, heading: impl Into<String>) -> Self {
        self.heading = Some(heading.into());
        self
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn columns(mut self, columns: u8) -> Self {
        self.columns = Some(columns);
        self
    }

    pub fn span(mut self, span: Span) -> Self {
        self.column_span = Some(span);
        self
    }

    pub fn fields(mut self, fields: impl IntoIterator<Item = Field>) -> Self {
        self.fields.extend(fields);
        self
    }
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum FieldType {
    Text,
    Email,
    Password,
    Tel,
    Number,
    Date,
    Select,
    Radio,
    Toggle,
    CheckboxList,
    Textarea,
    Tags,
    File,
    /// A type rendered by a component the app registered in React (`registerField`, `registerColumn`, `registerEntry`).
    #[serde(untagged)]
    Custom(String),
}

/// One input. `name` is the key in `values` and in the submitted data.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Field {
    pub name: String,
    pub label: String,
    #[serde(rename = "type")]
    pub kind: FieldType,
    #[serde(skip_serializing_if = "is_false")]
    pub required: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub helper_text: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SelectOption>,
    /// Selects: a text box filters the options as the user types.
    #[serde(skip_serializing_if = "is_false")]
    pub searchable: bool,
    /// Selects: where the options come from instead of `options`, for lists too long to send with
    /// the form. `GET {url}?search=kopi` answers with the matching options as
    /// `[{ "value", "label" }]`, and `GET {url}?value=3` with the option of the current value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column_span: Option<Span>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_length: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rows: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accept: Option<String>,
    #[serde(skip_serializing_if = "is_false")]
    pub multiple: bool,
    /// File fields: how many files the field holds at most.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_files: Option<u32>,
    /// File fields: the largest file, in kilobytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_size: Option<u32>,
    /// Settings for a custom component, read from `field.extra`.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub extra: BTreeMap<String, Value>,
    /// The value a create form starts with. Not sent with the field: the backend puts it in the
    /// form's `values`.
    #[serde(skip)]
    #[cfg_attr(feature = "schema", schemars(skip))]
    pub default_value: Option<Value>,
}

macro_rules! field_ctor {
    ($($fn_name:ident => $variant:ident),* $(,)?) => {
        $(pub fn $fn_name(name: impl Into<String>) -> Self { Self::new(name, FieldType::$variant) })*
    };
}

impl Field {
    fn new(name: impl Into<String>, kind: FieldType) -> Self {
        let name = name.into();
        Self {
            label: label_from_name(&name),
            name,
            kind,
            required: false,
            placeholder: None,
            helper_text: None,
            options: Vec::new(),
            searchable: false,
            options_url: None,
            column_span: None,
            max_length: None,
            rows: None,
            accept: None,
            multiple: false,
            max_files: None,
            max_size: None,
            extra: BTreeMap::new(),
            default_value: None,
        }
    }

    field_ctor! {
        text => Text, email => Email, password => Password, tel => Tel, number => Number,
        date => Date, select => Select, radio => Radio, toggle => Toggle,
        checkbox_list => CheckboxList, textarea => Textarea, tags => Tags, file => File,
    }

    /// A field of a type the app registered with `registerField(kind, Component)`.
    pub fn custom(name: impl Into<String>, kind: impl Into<String>) -> Self {
        Self::new(name, FieldType::Custom(kind.into()))
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    pub fn helper_text(mut self, text: impl Into<String>) -> Self {
        self.helper_text = Some(text.into());
        self
    }

    pub fn options<O: Into<SelectOption>>(mut self, options: impl IntoIterator<Item = O>) -> Self {
        self.options = options.into_iter().map(Into::into).collect();
        self
    }

    /// A select whose options are filtered by typing.
    pub fn searchable(mut self) -> Self {
        self.searchable = true;
        self
    }

    /// A searchable select that asks `url` for its options as the user types. See
    /// [`Field::options_url`](Self#structfield.options_url) for what the URL answers.
    pub fn options_url(mut self, url: impl Into<String>) -> Self {
        self.searchable = true;
        self.options_url = Some(url.into());
        self
    }

    pub fn span(mut self, span: Span) -> Self {
        self.column_span = Some(span);
        self
    }

    pub fn max_length(mut self, n: u32) -> Self {
        self.max_length = Some(n);
        self
    }

    pub fn rows(mut self, n: u32) -> Self {
        self.rows = Some(n);
        self
    }

    pub fn accept(mut self, mime: impl Into<String>) -> Self {
        self.accept = Some(mime.into());
        self
    }

    pub fn multiple(mut self) -> Self {
        self.multiple = true;
        self
    }

    /// For a file field with [`multiple`](Self::multiple): the form refuses more files than this.
    pub fn max_files(mut self, max: u32) -> Self {
        self.max_files = Some(max);
        self
    }

    /// The value a create form starts with, such as `true` for a toggle that starts on.
    pub fn default_value(mut self, value: impl Serialize) -> Self {
        self.default_value = serde_json::to_value(value).ok();
        self
    }

    /// For a file field: the form refuses files larger than this many kilobytes.
    pub fn max_size(mut self, kilobytes: u32) -> Self {
        self.max_size = Some(kilobytes);
        self
    }

    /// A setting for a custom component, for example `.extra("currency", "IDR")`.
    pub fn extra(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        self.extra.insert(key.into(), value.into());
        self
    }
}
