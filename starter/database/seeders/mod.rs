use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    admin().await?;
    users().await
}

/// Signs in to /admin with admin@contoh.test and "password".
#[seeder]
pub async fn admin() -> laravel::Result<()> {
    create!(User {
        name: "Admin",
        email: "admin@contoh.test",
        password: "password",
        email_verified_at: laravel::now(),
        is_admin: true,
    })
    .await?;

    Ok(())
}

/// A few accounts, two of them not verified yet, so "Perlu dilihat" has something to show.
#[seeder]
pub async fn users() -> laravel::Result<()> {
    User::factory().count(4).create().await?;
    User::factory().unverified().count(2).create().await?;

    Ok(())
}
