use laravel::auth::social::{self, Provider, Token};
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use serde::Deserialize;

use crate::http::handlers::accounts;
use crate::jobs::SyncCalendar;
use crate::models::{Account, CalendarEvent, CalendarProvider};
use crate::services::{google_calendar, outlook_calendar};

const CONNECTING: &str = "connecting_account";

#[derive(Deserialize)]
pub struct Connection {
    provider: Provider,
}

/// Sends the user to Google or Microsoft to let this app read and write the account's calendar.
pub async fn create(
    account: Account,
    session: Session,
    Params(Connection { provider }): Params<Connection>,
) -> laravel::Result<Redirect> {
    let Some(calendar) = calendar_provider(&provider) else {
        return Err(laravel::abort(404));
    };

    session.put(CONNECTING, account.id);

    let request = social::provider(provider);

    match calendar {
        CalendarProvider::Microsoft => request
            .scopes(outlook_calendar::SCOPES)
            .with([("prompt", "select_account")])
            .redirect(),
        _ => request
            .scopes(google_calendar::SCOPES)
            .with([("access_type", "offline"), ("prompt", "consent select_account")])
            .redirect(),
    }
}

/// The provider's callback: saves the granted token on the account that started the connection.
pub async fn store(session: Session, Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    let (Some(calendar), Some(account_id)) = (calendar_provider(&provider), session.pull::<i64>(CONNECTING)) else {
        return Ok(redirect!(accounts::index));
    };

    let mut account = Account::find_or_fail(account_id).await?;

    let profile = match social::user(provider).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => {
            inertia::flash("toast", "Connection cancelled")?;
            return Ok(redirect!(accounts::index));
        }
        Err(error) => return Err(error.into()),
    };

    let email = profile
        .email
        .map(|email| email.address)
        .or_else(|| account.email.clone());

    update!(account {
        provider: calendar,
        oauth_token: profile.token,
        email,
        feed_url: None::<String>,
        sync_error: None::<String>,
    })
    .await?;

    inertia::flash("toast", format!("Connected {}", account.name))?;
    SyncCalendar { account }.dispatch_sync().await?;

    Ok(redirect!(accounts::index))
}

pub async fn destroy(mut account: Account) -> laravel::Result<Redirect> {
    CalendarEvent::query()
        .filter(CalendarEvent::account_id.eq(account.id))
        .delete()
        .await?;

    update!(account {
        provider: CalendarProvider::Ics,
        oauth_token: None::<Token>,
        synced_at: None::<laravel::time::Timestamp>,
        sync_error: None::<String>,
    })
    .await?;

    Ok(redirect!(accounts::index))
}

fn calendar_provider(provider: &Provider) -> Option<CalendarProvider> {
    match provider.to_string().as_str() {
        "google" => Some(CalendarProvider::Google),
        "microsoft" => Some(CalendarProvider::Microsoft),
        _ => None,
    }
}
