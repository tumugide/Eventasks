use app::models::{Account, CalendarEvent, CalendarProvider};
use laravel::auth::social::{self, Provider};
use laravel::http::client;
use laravel::testing::prelude::*;

#[laravel::test]
async fn connecting_google_saves_the_token_on_that_account_and_syncs_it(app: Application) -> laravel::Result<()> {
    let social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("g-1").verified_email("me@gmail.com"),
    );
    let http = client::fake().with(
        "googleapis.com/calendar/*",
        json!({ "items": [{
            "id": "e1",
            "summary": "Dinner",
            "start": { "dateTime": laravel::now().timestamp().to_string() },
            "end": { "dateTime": (laravel::now().timestamp() + 1.hour()).to_string() },
        }] }),
    );
    let account = Account::factory()
        .with_feed("https://calendar.example.com/old.ics")
        .create()
        .name("Personal")
        .email(None::<String>)
        .await?;

    let redirect = app.get(format!("/accounts/{}/connect/google", account.id)).await;
    redirect.assert_redirect();
    social.assert_redirected(Provider::GOOGLE);

    app.get("/auth/google/callback")
        .with_cookies_from(&redirect)
        .await
        .assert_redirect_to("/accounts");

    let account = Account::find_or_fail(account.id).await?;
    assert_eq!(account.provider, CalendarProvider::Google);
    assert_eq!(account.email.as_deref(), Some("me@gmail.com"));
    assert!(account.feed_url.is_none());
    assert!(account.is_writable());
    assert_eq!(
        account.oauth_token.as_deref().map(|token| token.access.as_str()),
        Some("fake-token")
    );
    assert!(account.synced_at.is_some());

    http.assert_sent(|request| request.has_header("authorization", "Bearer fake-token"));
    assert_eq!(CalendarEvent::query().pluck(CalendarEvent::title).await?, ["Dinner"]);

    Ok(())
}

#[laravel::test]
async fn cancelling_the_connection_leaves_the_account_alone(app: Application) -> laravel::Result<()> {
    let _social = social::fake().denied(Provider::MICROSOFT);
    let account = Account::factory().create().await?;

    let redirect = app.get(format!("/accounts/{}/connect/microsoft", account.id)).await;

    app.get("/auth/microsoft/callback")
        .with_cookies_from(&redirect)
        .await
        .assert_redirect_to("/accounts");

    let account = Account::find_or_fail(account.id).await?;
    assert_eq!(account.provider, CalendarProvider::Ics);
    assert!(account.oauth_token.is_none());

    Ok(())
}

#[laravel::test]
async fn only_calendar_providers_can_be_connected(app: Application) -> laravel::Result<()> {
    let _social = social::fake();
    let account = Account::factory().create().await?;

    app.get(format!("/accounts/{}/connect/github", account.id))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn disconnecting_forgets_the_token_and_the_events(app: Application) -> laravel::Result<()> {
    let account = Account::factory().google().create().await?;
    let event = CalendarEvent::factory()
        .for_(CalendarEvent::account, &account)
        .create()
        .await?;

    app.delete(format!("/accounts/{}/connection", account.id))
        .await
        .assert_redirect_to("/accounts");

    let account = Account::find_or_fail(account.id).await?;
    assert_eq!(account.provider, CalendarProvider::Ics);
    assert!(account.oauth_token.is_none());
    app.assert_model_missing(&event).await;

    Ok(())
}
