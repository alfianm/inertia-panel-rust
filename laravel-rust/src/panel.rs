use std::marker::PhantomData;
use std::pin::Pin;

use inertia_panel::{AttentionEntry, Color, DashboardWidget, MenuItem, Method, NavGroup, NavItem};
use laravel::auth::{Access, Authenticatable};
use laravel::routing::Router;
use serde::Serialize;
use serde_json::{Value, json};

use crate::resource::{PanelResource, nav_item};
use crate::texts::PanelTexts;

/// The panel as a whole: where it lives, who signs in to it, its resources and its dashboard.
/// [`routes`](crate::routes) or [`PanelProvider`](crate::PanelProvider) turn it into pages.
pub trait Panel: Send + Sync + Sized + 'static {
    /// The application's user, as its session guard logs them in.
    type User: Authenticatable + Serialize;

    /// Where the panel lives. Its dashboard is here, and its login page at `{PATH}/login`.
    const PATH: &'static str = "/admin";

    /// The language of the buttons, titles and toasts the panel writes: `en` or `id`.
    const LOCALE: &'static str = "en";

    /// Whether a signed-in user may use the panel at all, such as `user.is_admin`. Every page and
    /// the login form check it. There's no default, so a new panel never opens to every account.
    fn can_access(user: &Self::User) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// The resources of the panel, in the order of the navigation:
    /// `resources.add::<ProductResource>().add::<UserResource>();`
    fn resources(resources: &mut Resources<Self>);

    /// What the dashboard shows under its title: stats, charts and short tables.
    fn widgets(
        _user: &Self::User,
    ) -> impl Future<Output = laravel::Result<Vec<DashboardWidget>>> + Send {
        async { Ok(Vec::new()) }
    }

    /// Changes to the layout the pages share: the brand, dark mode, more links in the user menu.
    /// It arrives with the app's name as the brand, the language, and the navigation built from
    /// [`resources`](Self::resources); the sign-out item is added after it.
    fn layout(panel: inertia_panel::Panel) -> inertia_panel::Panel {
        panel
    }

    /// The signed-in user as the layout and the dashboard show them: `{ id, name, email, avatar }`,
    /// read from the user's own fields of those names. Nothing else of the user is sent.
    fn account(user: &Self::User) -> Value {
        let fields = serde_json::to_value(user).unwrap_or(Value::Null);
        let mut account = serde_json::Map::new();
        for key in ["id", "name", "email", "avatar"] {
            if let Some(value) = fields.get(key).filter(|value| !value.is_null()) {
                account.insert(key.into(), value.clone());
            }
        }
        Value::Object(account)
    }

    /// Words on the login page, the dashboard and the user menu.
    fn texts() -> PanelTexts {
        PanelTexts::for_locale(Self::LOCALE)
    }
}

/// The user type of a resource's panel.
pub type UserOf<R> = <<R as PanelResource>::Panel as Panel>::User;

pub(crate) type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
type RoutesFn = fn(&mut Router);
type VisibleFn<P> = for<'a> fn(&'a <P as Panel>::User) -> BoxFuture<'a, laravel::Result<bool>>;
/// A resource's group and link.
type NavFn = fn(&str) -> laravel::Result<(Option<&'static str>, NavItem)>;
type AttentionFn = fn() -> BoxFuture<'static, laravel::Result<Option<Vec<AttentionEntry>>>>;

/// What the panel needs of one resource, without knowing its type.
struct Entry<P: Panel> {
    routes: RoutesFn,
    /// Whether the user may open its list.
    visible: VisibleFn<P>,
    nav: NavFn,
    attention: AttentionFn,
}

/// The resources of a panel, as [`Panel::resources`] lists them. The panel's routes and its
/// navigation both come from this list, so a resource is added in one place.
pub struct Resources<P: Panel> {
    entries: Vec<Entry<P>>,
    panel: PhantomData<fn() -> P>,
}

impl<P: Panel> Resources<P> {
    pub(crate) fn of() -> Self {
        let mut resources = Self {
            entries: Vec::new(),
            panel: PhantomData,
        };
        P::resources(&mut resources);
        resources
    }

    /// Adds a resource: its pages, and its link in the navigation.
    pub fn add<R: PanelResource<Panel = P>>(&mut self) -> &mut Self {
        self.entries.push(Entry {
            routes: crate::resource::routes::<R>,
            visible: visible::<R>,
            nav: nav_entry::<R>,
            attention: crate::attention::entries::<R>,
        });
        self
    }

    pub(crate) fn register(&self, route: &mut Router) {
        for entry in &self.entries {
            (entry.routes)(route);
        }
    }

    /// For each resource, whether `user` may open its list. Asks each resource once, so a page
    /// passes the answers to [`navigation`](Self::navigation) and [`attention`](Self::attention).
    pub(crate) async fn visible(&self, user: &P::User) -> laravel::Result<Vec<bool>> {
        let mut visible = Vec::with_capacity(self.entries.len());
        for entry in &self.entries {
            visible.push((entry.visible)(user).await?);
        }
        Ok(visible)
    }

    /// The navigation on `current_path`: the dashboard, then the `visible` resources, in groups
    /// by their [`GROUP`](PanelResource::GROUP) in the order they first appear.
    pub(crate) fn navigation(
        &self,
        visible: &[bool],
        current_path: &str,
    ) -> laravel::Result<Vec<NavGroup>> {
        let mut groups = vec![NavGroup::untitled()];
        if let Ok(url) = crate::layout::dashboard_url::<P>() {
            let item = NavItem::new(P::texts().dashboard, &url)
                .icon("dashboard")
                .active(current_path.trim_end_matches('/') == url.trim_end_matches('/'));
            groups[0].items.push(item);
        }
        for (entry, _) in self.entries.iter().zip(visible).filter(|(_, v)| **v) {
            let (group, item) = (entry.nav)(current_path)?;
            let position = groups
                .iter()
                .position(|existing| existing.group.as_deref() == group);
            match position {
                Some(index) => groups[index].items.push(item),
                None => groups.push(NavGroup {
                    group: group.map(str::to_owned),
                    items: vec![item],
                }),
            }
        }
        groups.retain(|group| !group.items.is_empty());
        Ok(groups)
    }

    /// The dashboard's "Needs a look" lines: the attention items of the `visible` resources, in
    /// their order. `None` when none of them marks a filter option, so there's nothing to check.
    pub(crate) async fn attention(
        &self,
        visible: &[bool],
    ) -> laravel::Result<Option<Vec<AttentionEntry>>> {
        let mut all: Option<Vec<AttentionEntry>> = None;
        for (entry, _) in self.entries.iter().zip(visible).filter(|(_, v)| **v) {
            if let Some(lines) = (entry.attention)().await? {
                all.get_or_insert_with(Vec::new).extend(lines);
            }
        }
        Ok(all)
    }
}

fn visible<'a, R: PanelResource>(user: &'a UserOf<R>) -> BoxFuture<'a, laravel::Result<bool>> {
    Box::pin(async move { Ok(R::can_view_any(user).await?.allowed()) })
}

fn nav_entry<R: PanelResource>(
    current_path: &str,
) -> laravel::Result<(Option<&'static str>, NavItem)> {
    Ok((R::GROUP, nav_item::<R>(current_path)?))
}

/// The shared layout of every panel page: brand, language, `navigation` and user menu, and the
/// signed-in user. Guests, on the login page, get no navigation.
pub(crate) fn layout<P: Panel>(
    user: Option<&P::User>,
    navigation: Vec<NavGroup>,
) -> (inertia_panel::Panel, Value) {
    let texts = P::texts();
    let mut panel = inertia_panel::Panel::new(laravel::config().app.name.clone()).locale(P::LOCALE);
    panel.navigation = navigation;
    let mut panel = P::layout(panel);
    if user.is_some()
        && let Ok(logout) = crate::auth::logout_url::<P>()
    {
        panel = panel.user_menu_item(
            MenuItem::new(texts.sign_out, logout)
                .icon("logout")
                .method(Method::Post)
                .color(Color::Danger),
        );
    }
    let auth = json!({ "user": user.map(P::account) });
    (panel, auth)
}
