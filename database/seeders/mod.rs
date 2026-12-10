mod initial_stop;

use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

pub use initial_stop::{initial_stop, metropolitan_link, monte_cristo_stop, santos_saraiva_stop};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    initial_stop().await?;
    metropolitan_link().await?;
    monte_cristo_stop().await?;
    santos_saraiva_stop().await?;

    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    Ok(())
}
