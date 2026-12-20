use serde::{Serialize, Serializer};

/// Colors the template knows. Each maps to a soft background and a strong text tone.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum Color {
    Primary,
    Gray,
    Info,
    Success,
    Warning,
    Danger,
}

/// HTTP method for an action or a form.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum Method {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

/// Horizontal alignment for a column or an infolist section.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum Align {
    Start,
    Center,
    End,
}

/// How many grid columns a section, field or entry spans: a number, or the full row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Span {
    Cols(u8),
    Full,
}

impl Serialize for Span {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Span::Cols(n) => s.serialize_u8(*n),
            Span::Full => s.serialize_str("full"),
        }
    }
}

#[cfg(feature = "schema")]
impl schemars::JsonSchema for Span {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Span".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({ "anyOf": [{ "type": "integer", "minimum": 0, "maximum": 255 }, { "const": "full" }] })
    }
}

/// How a raw value is shown, written in the panel's locale by the browser.
///
/// Send dates as ISO strings (`2026-12-05`, or a timestamp such as `2026-12-05T08:30:00Z`)
/// and numbers as numbers, so sorting and filtering keep working on the real column.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Format {
    #[serde(rename = "type")]
    pub kind: FormatType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<DateStyle>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decimals: Option<u8>,
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum FormatType {
    Date,
    Datetime,
    Number,
    Money,
    Percent,
}

/// How long a date is written: `short` (05/12/26), `medium` (5 Des 2026, the default), `long` (5 Desember 2026).
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum DateStyle {
    Short,
    Medium,
    Long,
}

impl Format {
    fn new(kind: FormatType) -> Self {
        Self {
            kind,
            style: None,
            currency: None,
            decimals: None,
        }
    }

    /// A calendar date. A timestamp is shown as its date in the panel's time zone.
    pub fn date() -> Self {
        Self::new(FormatType::Date)
    }

    /// Date and time, in the panel's time zone.
    pub fn datetime() -> Self {
        Self::new(FormatType::Datetime)
    }

    /// A number with the locale's separators: 1.234.567,5.
    pub fn number() -> Self {
        Self::new(FormatType::Number)
    }

    /// An amount in an ISO 4217 currency, such as `Format::money("IDR").decimals(0)`.
    pub fn money(currency: impl Into<String>) -> Self {
        Self {
            currency: Some(currency.into()),
            ..Self::new(FormatType::Money)
        }
    }

    /// A fraction shown as a percent: 0.25 becomes 25%.
    pub fn percent() -> Self {
        Self::new(FormatType::Percent)
    }

    pub fn style(mut self, style: DateStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Fixed digits after the decimal point.
    pub fn decimals(mut self, decimals: u8) -> Self {
        self.decimals = Some(decimals);
        self
    }
}

/// One choice in a select, radio, checkbox list or filter.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct SelectOption {
    pub value: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl SelectOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
        }
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }
}

impl From<&str> for SelectOption {
    fn from(v: &str) -> Self {
        SelectOption::new(v, v)
    }
}

impl From<String> for SelectOption {
    fn from(v: String) -> Self {
        SelectOption::new(v.clone(), v)
    }
}

impl From<(&str, &str)> for SelectOption {
    fn from((value, label): (&str, &str)) -> Self {
        SelectOption::new(value, label)
    }
}

/// Default label from a field name: `created_at` becomes `Created at`.
/// The Go module uses the same rule, so both backends produce the same JSON.
pub fn label_from_name(name: &str) -> String {
    let spaced: String = name
        .chars()
        .map(|c| {
            if c == '_' || c == '-' || c == '.' {
                ' '
            } else {
                c
            }
        })
        .collect();
    let mut chars = spaced.trim().chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

pub(crate) fn is_false(b: &bool) -> bool {
    !*b
}

/// Text as one part of a URL, a path segment or a query value: letters, digits and `-_.~` stay,
/// every other byte is `%XX`. Record keys, filter values and field names go through it.
pub fn encode_uri_component(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}
