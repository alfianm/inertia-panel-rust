use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

use crate::common::{is_false, label_from_name, Align, Color, Format, Span};

/// The read-only record layout on `admin/resources/view`.
#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Infolist {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<u8>,
    pub sections: Vec<InfoSection>,
}

impl Infolist {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn columns(mut self, columns: u8) -> Self {
        self.columns = Some(columns);
        self
    }

    pub fn section(mut self, section: InfoSection) -> Self {
        self.sections.push(section);
        self
    }
}

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct InfoSection {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column_span: Option<Span>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub align: Option<Align>,
    pub entries: Vec<Entry>,
}

impl InfoSection {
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

    pub fn align(mut self, align: Align) -> Self {
        self.align = Some(align);
        self
    }

    pub fn entries(mut self, entries: impl IntoIterator<Item = Entry>) -> Self {
        self.entries.extend(entries);
        self
    }
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum EntryType {
    Text,
    Badge,
    Boolean,
    Tags,
    Avatar,
    Stat,
    KeyValue,
    Repeatable,
    /// The image at the URL in the record, or a gallery of the images when it holds a list.
    Image,
    /// Links to the files at the URL, or the list of URLs, in the record.
    Files,
    /// A type rendered by a component the app registered in React (`registerField`, `registerColumn`, `registerEntry`).
    #[serde(untagged)]
    Custom(String),
}

/// One value on the view page. `name` is the key read from `record`.
///
/// * `KeyValue` reads an array of `{ "key", "value" }`.
/// * `Repeatable` reads an array of `{ "title", "description", "meta", "color" }`.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub name: String,
    pub label: String,
    #[serde(rename = "type")]
    pub kind: EntryType,
    #[serde(skip_serializing_if = "is_false")]
    pub hidden_label: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("enum" = ["lg"])))]
    pub size: Option<&'static str>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub colors: BTreeMap<String, Color>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// For an image entry: the record key of a color shown above the placeholder when there's no image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column_span: Option<Span>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub true_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub false_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<Format>,
    /// Settings for a custom component, read from `entry.extra`.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub extra: BTreeMap<String, Value>,
}

macro_rules! entry_ctor {
    ($($fn_name:ident => $variant:ident),* $(,)?) => {
        $(pub fn $fn_name(name: impl Into<String>) -> Self { Self::new(name, EntryType::$variant) })*
    };
}

impl Entry {
    fn new(name: impl Into<String>, kind: EntryType) -> Self {
        let name = name.into();
        Self {
            label: label_from_name(&name),
            name,
            kind,
            hidden_label: false,
            size: None,
            colors: BTreeMap::new(),
            placeholder: None,
            fallback_color: None,
            column_span: None,
            icon: None,
            color: None,
            true_label: None,
            false_label: None,
            key_label: None,
            value_label: None,
            format: None,
            extra: BTreeMap::new(),
        }
    }

    entry_ctor! {
        text => Text, badge => Badge, boolean => Boolean, tags => Tags, avatar => Avatar,
        stat => Stat, key_value => KeyValue, repeatable => Repeatable, image => Image,
        files => Files,
    }

    /// An entry of a type the app registered with `registerEntry(kind, Component)`.
    pub fn custom(name: impl Into<String>, kind: impl Into<String>) -> Self {
        Self::new(name, EntryType::Custom(kind.into()))
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn hidden_label(mut self) -> Self {
        self.hidden_label = true;
        self
    }

    /// Large, bold text, for a name or a headline value.
    pub fn large(mut self) -> Self {
        self.size = Some("lg");
        self
    }

    pub fn color_for(mut self, value: impl Into<String>, color: Color) -> Self {
        self.colors.insert(value.into(), color);
        self
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    /// For an image entry: a record without an image shows the color in `record_key`, such as a
    /// product's own color, with the placeholder under it.
    pub fn fallback_color(mut self, record_key: impl Into<String>) -> Self {
        self.fallback_color = Some(record_key.into());
        self
    }

    pub fn span(mut self, span: Span) -> Self {
        self.column_span = Some(span);
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn bool_labels(mut self, yes: impl Into<String>, no: impl Into<String>) -> Self {
        self.true_label = Some(yes.into());
        self.false_label = Some(no.into());
        self
    }

    pub fn headers(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.key_label = Some(key.into());
        self.value_label = Some(value.into());
        self
    }

    /// Show the value as a date, number or amount, for example `.format(Format::datetime())`.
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
