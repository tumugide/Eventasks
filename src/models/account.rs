use laravel::crypt::Encrypted;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::CalendarEvent;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AccountColor {
    Sky,
    Violet,
    Emerald,
    Amber,
    Rose,
    Slate,
}

#[model]
pub struct Account {
    pub id: i64,
    pub name: String,
    pub email: Option<String>,
    pub color: AccountColor,
    #[serde(skip)]
    pub feed_url: Option<Encrypted<String>>,
    pub synced_at: Option<Timestamp>,
    pub sync_error: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub events: HasMany<CalendarEvent>,
}

impl Account {
    pub fn is_connected(&self) -> bool {
        self.feed_url.is_some()
    }
}

#[factory(Account)]
pub struct AccountFactory;

impl AccountFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Account> {
        create!(Account {
            name: fake.word(),
            email: fake.unique().email(),
            color: AccountColor::Sky,
        })
    }

    pub fn with_feed(self, url: impl Into<String>) -> Self {
        let url = url.into();
        self.state(move |account, _| account.feed_url(&url))
    }
}
