use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_admin_signs_in_to_the_panel(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory().admin() { password: "password" }).await?;

    app.get("/admin").await.assert_redirect_to("/admin/login");
    app.post("/admin/login")
        .json(json!({ "email": admin.email, "password": "password", "remember": false }))
        .await
        .assert_redirect_to("/admin")
        .assert_authenticated_as(&admin);

    Ok(())
}

#[laravel::test]
async fn the_user_list_points_out_unverified_accounts(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    User::factory().unverified().create().await?;

    app.get("/admin/users")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("table.attention", 1)
        .equals("table.attention.0.label", "Belum diverifikasi")
        .equals("table.attention.0.count", 1)
        .equals("table.attention.0.color", "warning");

    app.get("/admin/users?filters[verified]=tidak")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("records.data", 1)
        .equals("records.data.0._tone", "warning");

    Ok(())
}

#[laravel::test]
async fn the_dashboard_gathers_what_needs_a_look(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    User::factory().unverified().create().await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("widgets.0.label", "Pengguna")
        .equals("widgets.0.value", "2")
        .equals("widgets.1.type", "attention")
        .equals("widgets.1.items.0.resource", "Pengguna")
        .equals("widgets.1.items.0.url", "/admin/users?filters[verified]=tidak");

    Ok(())
}
