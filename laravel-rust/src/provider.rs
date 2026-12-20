use std::marker::PhantomData;

use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::auth::routes;
use crate::panel::Panel;

/// Installs a panel in the app: its login page, dashboard and resource pages, in the `web` group
/// under [`Panel::PATH`].
///
/// ```ignore
/// // src/app.rs
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(PanelProvider::<Admin>::new());
///     })
/// ```
pub struct PanelProvider<P>(PhantomData<fn() -> P>);

impl<P: Panel> PanelProvider<P> {
    #[must_use]
    pub fn new() -> Self {
        Self(PhantomData)
    }
}

impl<P: Panel> Default for PanelProvider<P> {
    fn default() -> Self {
        Self::new()
    }
}

impl<P: Panel> ServiceProvider for PanelProvider<P> {
    fn register(&self, app: &mut Registrar) {
        app.routing().web(routes::<P>);
    }
}
