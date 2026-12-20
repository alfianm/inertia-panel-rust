//! What every panel page shares, and the dashboard.

use inertia_panel::{AttentionEntry, DashboardPage, DashboardWidget, NavGroup, PageMeta};
use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::inertia::{self, Page};
use serde::Serialize;
use serde_json::Value;

use crate::panel::{Panel, Resources, layout};
use crate::resource::path;

/// A page's own props with the panel's `panel` and `auth`, so the app's Inertia middleware
/// needn't share them.
#[derive(Serialize)]
struct WithLayout<T> {
    #[serde(flatten)]
    page: T,
    panel: inertia_panel::Panel,
    auth: Value,
}

/// A panel page. Its props are encrypted in the browser history, so after signing out the back
/// button can't show them again.
pub(crate) async fn render<P: Panel>(
    request: &Request,
    user: Option<&P::User>,
    component: &str,
    props: impl Serialize,
) -> laravel::Result<Page> {
    let navigation = match user {
        Some(user) => {
            let resources = Resources::<P>::of();
            let visible = resources.visible(user).await?;
            resources.navigation(&visible, request.path())?
        }
        None => Vec::new(),
    };
    Ok(render_with::<P>(user, navigation, component, props))
}

/// [`render`] with the navigation already built.
pub(crate) fn render_with<P: Panel>(
    user: Option<&P::User>,
    navigation: Vec<NavGroup>,
    component: &str,
    props: impl Serialize,
) -> Page {
    let (panel, auth) = layout::<P>(user, navigation);
    let props = WithLayout {
        page: props,
        panel,
        auth,
    };
    inertia::render(component, props).encrypt_history(true)
}

/// `GET {PATH}`: the dashboard, with the panel's widgets.
pub(crate) async fn dashboard<P: Panel>(
    Authenticated(user): Authenticated<P::User>,
    request: Request,
) -> laravel::Result<Page> {
    P::can_access(&user).await?.authorize()?;
    let (widgets, navigation) = dashboard_content::<P>(&user, request.path()).await?;
    let page = DashboardPage::new(PageMeta::new(P::texts().dashboard)).widgets(widgets);

    Ok(render_with::<P>(
        Some(&user),
        navigation,
        DashboardPage::COMPONENT,
        page,
    ))
}

/// The panel's widgets for `user`, and the navigation. Each attention widget the app left empty
/// gets the attention items of every resource the user may list.
pub(crate) async fn dashboard_content<P: Panel>(
    user: &P::User,
    current_path: &str,
) -> laravel::Result<(Vec<DashboardWidget>, Vec<NavGroup>)> {
    let resources = Resources::<P>::of();
    let visible = resources.visible(user).await?;
    let navigation = resources.navigation(&visible, current_path)?;
    let mut widgets = P::widgets(user).await?;
    if widgets.iter().any(to_fill) {
        let items = resources.attention(&visible).await?;
        fill_attention(&mut widgets, items.as_deref());
    }
    Ok((widgets, navigation))
}

/// An attention widget the adapter fills: one the app left without items.
fn to_fill(widget: &DashboardWidget) -> bool {
    matches!(widget, DashboardWidget::Attention(attention) if attention.items.is_empty())
}

/// Puts `items` into the attention widgets the app left empty. With no items to put, because no
/// resource the user may list marks a filter option, those widgets are left out: "All clear"
/// would claim a check that never happened.
pub(crate) fn fill_attention(widgets: &mut Vec<DashboardWidget>, items: Option<&[AttentionEntry]>) {
    let Some(items) = items else {
        widgets.retain(|widget| !to_fill(widget));
        return;
    };
    for widget in widgets.iter_mut() {
        if let DashboardWidget::Attention(attention) = widget
            && attention.items.is_empty()
        {
            attention.items = items.to_vec();
        }
    }
}

/// The path of the panel's dashboard, such as `/admin`.
///
/// # Errors
///
/// Fails when the panel's routes aren't registered.
pub fn dashboard_url<P: Panel>() -> laravel::Result<String> {
    Ok(path(&laravel::url::route(dashboard::<P>, ())?).to_owned())
}
