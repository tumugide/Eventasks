use laravel::auth::social::Token;
use laravel::config::social::Social;
use laravel::http::client;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::{Timestamp, civil::Date, tz::TimeZone};
use serde_json::Value;

use crate::models::{Account, CalendarProvider};
use crate::services::ics::Occurrence;
use crate::services::{google_calendar, outlook_calendar};

/// An event as the user wrote it in the event form, ready to send to Google or Outlook.
#[derive(Debug, Clone)]
pub struct EventDraft {
    pub title: String,
    pub location: Option<String>,
    pub description: Option<String>,
    pub when: When,
}

#[derive(Debug, Clone, Copy)]
pub enum When {
    AllDay(Date),
    Timed { starts: Timestamp, ends: Timestamp },
}

pub async fn events(
    account: &mut Account,
    from: Timestamp,
    until: Timestamp,
    tz: &TimeZone,
) -> laravel::Result<Vec<Occurrence>> {
    let access = access_token(account).await?;

    match account.provider {
        CalendarProvider::Google => google_calendar::events(&access, from, until, tz).await,
        CalendarProvider::Microsoft => outlook_calendar::events(&access, from, until, tz).await,
        CalendarProvider::Ics => Err(read_only()),
    }
}

pub async fn create(account: &mut Account, draft: &EventDraft, tz: &TimeZone) -> laravel::Result<Occurrence> {
    let access = access_token(account).await?;

    match account.provider {
        CalendarProvider::Google => google_calendar::create(&access, draft, tz).await,
        CalendarProvider::Microsoft => outlook_calendar::create(&access, draft, tz).await,
        CalendarProvider::Ics => Err(read_only()),
    }
}

pub async fn update(account: &mut Account, id: &str, draft: &EventDraft, tz: &TimeZone) -> laravel::Result<Occurrence> {
    let access = access_token(account).await?;

    match account.provider {
        CalendarProvider::Google => google_calendar::update(&access, id, draft, tz).await,
        CalendarProvider::Microsoft => outlook_calendar::update(&access, id, draft, tz).await,
        CalendarProvider::Ics => Err(read_only()),
    }
}

pub async fn delete(account: &mut Account, id: &str) -> laravel::Result<()> {
    let access = access_token(account).await?;

    match account.provider {
        CalendarProvider::Google => google_calendar::delete(&access, id).await,
        CalendarProvider::Microsoft => outlook_calendar::delete(&access, id).await,
        CalendarProvider::Ics => Err(read_only()),
    }
}

/// The account's access token, refreshed and saved first when it's about to expire.
async fn access_token(account: &mut Account) -> laravel::Result<String> {
    let Some(token) = account.oauth_token.as_deref().cloned() else {
        return Err(laravel::Error::msg(format!("{} isn't connected", account.name)));
    };

    if token
        .expires_at
        .is_none_or(|expires_at| expires_at > laravel::now().timestamp() + 1.minute())
    {
        return Ok(token.access);
    }

    let refreshed = refresh(account.provider, token).await?;
    let access = refreshed.access.clone();

    update!(account { oauth_token: refreshed }).await?;

    Ok(access)
}

async fn refresh(provider: CalendarProvider, token: Token) -> laravel::Result<Token> {
    let config = laravel::config();
    let social = config.section::<Social>();

    let (name, url, scopes) = match provider {
        CalendarProvider::Google => ("google", "https://oauth2.googleapis.com/token".to_owned(), None),
        CalendarProvider::Microsoft => (
            "microsoft",
            format!(
                "https://login.microsoftonline.com/{}/oauth2/v2.0/token",
                social.microsoft_tenant
            ),
            Some(outlook_calendar::SCOPES.join(" ")),
        ),
        CalendarProvider::Ics => return Err(read_only()),
    };

    let (Some(credentials), Some(refresh_token)) = (social.client(name), token.refresh.as_deref()) else {
        return Err(laravel::Error::msg(
            "The calendar's sign-in expired. Reconnect it on the Accounts page.",
        ));
    };

    let mut form = vec![
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh_token),
        ("client_id", credentials.client_id.as_str()),
        ("client_secret", credentials.client_secret.as_str()),
    ];

    if let Some(scopes) = &scopes {
        form.push(("scope", scopes));
    }

    let response: Value = client::post(url).form(form).ensure_successful().await?.json()?;

    let Some(access) = response["access_token"].as_str() else {
        return Err(laravel::Error::msg(
            "The calendar's sign-in couldn't be refreshed. Reconnect it.",
        ));
    };

    Ok(Token {
        access: access.to_owned(),
        refresh: response["refresh_token"].as_str().map(str::to_owned).or(token.refresh),
        expires_at: response["expires_in"]
            .as_i64()
            .map(|seconds| laravel::now().timestamp() + seconds.seconds()),
        scopes: token.scopes,
    })
}

fn read_only() -> laravel::Error {
    laravel::Error::msg("This calendar is read-only")
}
