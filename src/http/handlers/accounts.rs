use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde_json::{Value, json};

use crate::jobs::SyncCalendar;
use crate::models::{Account, AccountColor};

#[laravel::input(fills = Account)]
#[validate(anyone)]
pub struct NewAccount {
    #[validate(required, max_length(50))]
    pub name: String,
    #[validate(email, max_length(255))]
    pub email: Option<String>,
    #[validate(required)]
    pub color: AccountColor,
    #[fill(skip)]
    #[validate(url("http", "https", "webcal"))]
    pub feed_url: Option<String>,
}

#[laravel::input(fills = Account)]
#[validate(anyone)]
pub struct EditAccount {
    #[validate(required, max_length(50))]
    pub name: Sometimes<String>,
    #[validate(email, max_length(255))]
    pub email: Sometimes<Option<String>>,
    pub color: Sometimes<AccountColor>,
    /// Left blank to keep the current feed, since the saved URL is never sent back to the browser.
    #[fill(skip)]
    #[validate(url("http", "https", "webcal"))]
    pub feed_url: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let accounts: Vec<Value> = Account::query()
        .order_by(Account::id)
        .get()
        .await?
        .iter()
        .map(summary)
        .collect();

    Ok(inertia::render("Accounts", props! { accounts }))
}

pub async fn store(Valid(input): Valid<NewAccount>) -> laravel::Result<Redirect> {
    let account = match &input.feed_url {
        Some(feed_url) => create!(Account { feed_url, ..&input }).await?,
        None => create!(Account { ..&input }).await?,
    };

    if account.is_connected() {
        SyncCalendar { account }.dispatch().await?;
    }

    Ok(redirect!(index))
}

pub async fn update(mut account: Account, Valid(input): Valid<EditAccount>) -> laravel::Result<Redirect> {
    update!(account { ..&input }).await?;

    if let Some(feed_url) = &input.feed_url {
        update!(account {
            feed_url,
            sync_error: None::<String>
        })
        .await?;
        SyncCalendar { account }.dispatch().await?;
    }

    Ok(redirect!(index))
}

pub async fn destroy(account: Account) -> laravel::Result<Redirect> {
    account.delete().await?;

    Ok(redirect!(index))
}

pub fn summary(account: &Account) -> Value {
    json!({
        "id": account.id,
        "name": account.name,
        "email": account.email,
        "color": account.color,
        "connected": account.is_connected(),
        "synced_at": account.synced_at,
        "sync_error": account.sync_error,
    })
}
