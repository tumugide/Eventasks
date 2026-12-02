use laravel::auth::social::Token;
use laravel::crypt::Encrypted;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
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

/// Where an account's events come from: a read-only iCal link, or a calendar API this app may write to.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CalendarProvider {
    Ics,
    Google,
    Microsoft,
}

#[model]
pub struct Account {
    pub id: i64,
    pub name: String,
    pub email: Option<String>,
    pub color: AccountColor,
    #[serde(skip)]
    pub feed_url: Option<Encrypted<String>>,
    #[default]
    pub provider: CalendarProvider,
    #[serde(skip)]
    pub oauth_token: Option<Encrypted<Token>>,
    pub synced_at: Option<Timestamp>,
    pub sync_error: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub events: HasMany<CalendarEvent>,
}

impl Account {
    /// Every account with a calendar to sync, whether through an iCal link or a calendar API.
    pub async fn connected() -> laravel::Result<Vec<Account>> {
        Account::query()
            .filter(Account::feed_url.is_not_null() | Account::oauth_token.is_not_null())
            .order_by(Account::id)
            .get()
            .await
    }

    pub fn is_connected(&self) -> bool {
        self.feed_url.is_some() || self.oauth_token.is_some()
    }

    pub fn is_writable(&self) -> bool {
        self.provider != CalendarProvider::Ics && self.oauth_token.is_some()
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

    pub fn google(self) -> Self {
        self.state(|account, _| account.provider(CalendarProvider::Google).oauth_token(fake_token()))
    }

    pub fn microsoft(self) -> Self {
        self.state(|account, _| account.provider(CalendarProvider::Microsoft).oauth_token(fake_token()))
    }
}

fn fake_token() -> Token {
    Token {
        access: "access-token".to_owned(),
        refresh: Some("refresh-token".to_owned()),
        expires_at: Some(laravel::now().timestamp() + 1.hour()),
        scopes: Vec::new(),
    }
}
