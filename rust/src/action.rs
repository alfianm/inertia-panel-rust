use serde::Serialize;

use crate::common::{is_false, label_from_name, Color, Method};
use crate::form::Form;

/// A button the user can press: in the page header, on a table row, or for selected rows.
///
/// * With `url` and no `method` (or `Method::Get`) it opens that page. `{id}` is replaced
///   with the record id on table rows.
/// * With `url` and another method it sends the modal form data there.
/// * Without `url` the template posts `{ ids, data }` to `resource.urls.actions`.
/// * With `requires_confirmation` or a `modal`, the template asks first.
/// * With `download`, `url` answers with a file: the template opens `url?ids=1,2` as a plain
///   browser request.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Action {
    pub name: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<Method>,
    #[serde(skip_serializing_if = "is_false")]
    pub requires_confirmation: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modal: Option<Modal>,
    #[serde(skip_serializing_if = "is_false")]
    pub download: bool,
}

impl Action {
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            label: label_from_name(&name),
            name,
            color: None,
            icon: None,
            url: None,
            method: None,
            requires_confirmation: false,
            modal: None,
            download: false,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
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

    /// Page to open, or endpoint to send to when combined with [`Action::method`].
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    pub fn method(mut self, method: Method) -> Self {
        self.method = Some(method);
        self
    }

    pub fn requires_confirmation(mut self) -> Self {
        self.requires_confirmation = true;
        self
    }

    pub fn modal(mut self, modal: Modal) -> Self {
        self.modal = Some(modal);
        self
    }

    /// `url` answers with a file: the template opens it as a plain browser request, not an
    /// Inertia visit, with the record ids in the query (`?ids=1,2`).
    pub fn download(mut self) -> Self {
        self.download = true;
        self
    }
}

/// The dialog an action opens before it runs.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Modal {
    pub heading: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub form: Option<Form>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub submit_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub submit_color: Option<Color>,
    /// The values the form starts with, by field name, such as each field's default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<serde_json::Map<String, serde_json::Value>>,
}

impl Modal {
    pub fn new(heading: impl Into<String>) -> Self {
        Self {
            heading: heading.into(),
            description: None,
            form: None,
            submit_label: None,
            submit_color: None,
            values: None,
        }
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Fields the user fills in before the action runs. Values arrive as `data`.
    pub fn form(mut self, form: Form) -> Self {
        self.form = Some(form);
        self
    }

    pub fn submit_label(mut self, label: impl Into<String>) -> Self {
        self.submit_label = Some(label.into());
        self
    }

    pub fn submit_color(mut self, color: Color) -> Self {
        self.submit_color = Some(color);
        self
    }

    /// The values the form starts with, by field name. Fields left out start empty.
    pub fn values(mut self, values: serde_json::Map<String, serde_json::Value>) -> Self {
        self.values = Some(values);
        self
    }
}
