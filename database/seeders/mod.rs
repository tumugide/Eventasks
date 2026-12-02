use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Account, AccountColor};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!([
        Account {
            name: "Personal",
            color: AccountColor::Sky
        },
        Account {
            name: "School",
            color: AccountColor::Amber
        },
        Account {
            name: "Personal 2",
            color: AccountColor::Violet
        },
        Account {
            name: "Work 1",
            color: AccountColor::Emerald
        },
        Account {
            name: "Work 2",
            color: AccountColor::Rose
        },
    ])
    .await?;

    Ok(())
}
