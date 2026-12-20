use inertia_panel::prelude::*;
use inertia_panel_laravel::Resources;
use laravel::auth::Access;

pub mod users;

use crate::models::User;
use users::UserResource;

/// The admin panel at `/admin`: only users marked as admins sign in to it.
pub struct Admin;

impl inertia_panel_laravel::Panel for Admin {
    type User = User;

    const PATH: &'static str = "/admin";
    const LOCALE: &'static str = "id";

    async fn can_access(user: &User) -> laravel::Result<Access> {
        Ok(user.is_admin.into())
    }

    /// Each resource added here gets its pages and its link in the navigation.
    fn resources(resources: &mut Resources<Self>) {
        resources.add::<UserResource>();
    }

    fn layout(panel: Panel) -> Panel {
        panel
            .brand(format!("{} Admin", laravel::config().app.name))
            // The accent of buttons, links and the active menu item. Change it to your own.
            .primary_color("#2c5cc5")
            .dark_mode()
    }

    async fn widgets(_admin: &User) -> laravel::Result<Vec<DashboardWidget>> {
        let users = User::query().count().await?;

        Ok(vec![
            Widget::stat("Pengguna", users).icon("users").into(),
            // Filled by the panel from the filter options the resources mark with `.attention(..)`.
            DashboardWidget::attention("Perlu dilihat"),
        ])
    }
}
