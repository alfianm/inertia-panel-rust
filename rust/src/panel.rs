use std::collections::BTreeMap;

use serde::Serialize;

use crate::common::{is_false, Color, Method};

/// Shared prop `panel`: brand, sidebar and account menu. Share it from your Inertia middleware.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Panel {
    pub brand: Brand,
    #[serde(skip_serializing_if = "is_false")]
    pub dark_mode: bool,
    /// The accent of buttons, links and the active page, as a hex color such as `#1f3f73`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_color: Option<String>,
    /// Language of the panel's own texts. React ships `en` (the default) and `id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// Single texts replaced by key, such as `table.search`.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub strings: BTreeMap<String, String>,
    /// IANA time zone for timestamps shown with `Format::datetime()`, such as `Asia/Jakarta`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    pub navigation: Vec<NavGroup>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub user_menu: Vec<MenuItem>,
}

impl Panel {
    pub fn new(brand_name: impl Into<String>) -> Self {
        Self {
            brand: Brand {
                name: brand_name.into(),
                logo: None,
            },
            dark_mode: false,
            primary_color: None,
            locale: None,
            strings: BTreeMap::new(),
            timezone: None,
            navigation: Vec::new(),
            user_menu: Vec::new(),
        }
    }

    /// The name shown at the top of the sidebar and on the login page.
    pub fn brand(mut self, name: impl Into<String>) -> Self {
        self.brand.name = name.into();
        self
    }

    pub fn logo(mut self, url: impl Into<String>) -> Self {
        self.brand.logo = Some(url.into());
        self
    }

    /// Show the light/dark switch in the top bar.
    pub fn dark_mode(mut self) -> Self {
        self.dark_mode = true;
        self
    }

    /// The accent of buttons, links and the active page, such as `"#1f3f73"`. The panel darkens or
    /// lightens it where needed, so text on it and text in it stay readable in both themes.
    pub fn primary_color(mut self, hex: impl Into<String>) -> Self {
        self.primary_color = Some(hex.into());
        self
    }

    /// The language of buttons, labels and messages the panel writes itself, such as `"id"`.
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// Replace one of the panel's texts, for example `.string("table.search", "Telusuri")`.
    pub fn string(mut self, key: impl Into<String>, text: impl Into<String>) -> Self {
        self.strings.insert(key.into(), text.into());
        self
    }

    /// Show timestamps in this IANA zone, such as `"Asia/Jakarta"`, instead of the browser's.
    pub fn timezone(mut self, zone: impl Into<String>) -> Self {
        self.timezone = Some(zone.into());
        self
    }

    pub fn group(mut self, group: NavGroup) -> Self {
        self.navigation.push(group);
        self
    }

    pub fn user_menu_item(mut self, item: MenuItem) -> Self {
        self.user_menu.push(item);
        self
    }
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Brand {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo: Option<String>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct NavGroup {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    pub items: Vec<NavItem>,
}

impl NavGroup {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            group: Some(label.into()),
            items: Vec::new(),
        }
    }

    /// Items shown without a group heading.
    pub fn untitled() -> Self {
        Self {
            group: None,
            items: Vec::new(),
        }
    }

    pub fn item(mut self, item: NavItem) -> Self {
        self.items.push(item);
        self
    }
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct NavItem {
    pub label: String,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge: Option<String>,
    /// Set this on the item for the current page.
    #[serde(skip_serializing_if = "is_false")]
    pub active: bool,
}

impl NavItem {
    pub fn new(label: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            url: url.into(),
            icon: None,
            badge: None,
            active: false,
        }
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn badge(mut self, badge: impl ToString) -> Self {
        self.badge = Some(badge.to_string());
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct MenuItem {
    pub label: String,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<Method>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
}

impl MenuItem {
    pub fn new(label: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            url: url.into(),
            icon: None,
            method: None,
            color: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn method(mut self, method: Method) -> Self {
        self.method = Some(method);
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum FlashType {
    Success,
    Info,
    Warning,
    Danger,
}

/// Shared prop `flash`: a one-time notification shown as a toast.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Flash {
    #[serde(rename = "type")]
    pub kind: FlashType,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

impl Flash {
    pub fn new(kind: FlashType, title: impl Into<String>) -> Self {
        Self {
            kind,
            title: title.into(),
            body: None,
        }
    }

    pub fn success(title: impl Into<String>) -> Self {
        Self::new(FlashType::Success, title)
    }

    pub fn info(title: impl Into<String>) -> Self {
        Self::new(FlashType::Info, title)
    }

    pub fn warning(title: impl Into<String>) -> Self {
        Self::new(FlashType::Warning, title)
    }

    pub fn danger(title: impl Into<String>) -> Self {
        Self::new(FlashType::Danger, title)
    }

    pub fn body(mut self, text: impl Into<String>) -> Self {
        self.body = Some(text.into());
        self
    }
}
