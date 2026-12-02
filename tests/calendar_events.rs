use app::models::{Account, CalendarEvent};
use laravel::auth::social::Token;
use laravel::http::Method;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

fn in_new_york() -> Application {
    app::testing::configure()
        .with_env("CALENDAR_TIMEZONE", "America/New_York")
        .with_env("GOOGLE_CLIENT_ID", "google-client")
        .with_env("GOOGLE_CLIENT_SECRET", "google-secret")
        .create()
}

fn google_event(id: &str, summary: &str) -> serde_json::Value {
    json!({
        "id": id,
        "summary": summary,
        "location": "Library",
        "htmlLink": format!("https://calendar.google.com/event?eid={id}"),
        "start": { "dateTime": "2027-01-15T09:30:00-05:00" },
        "end": { "dateTime": "2027-01-15T10:30:00-05:00" },
    })
}

#[laravel::test(app = in_new_york)]
async fn events_can_be_added_to_a_google_calendar(app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with("googleapis.com/calendar/*", google_event("g1", "Study group"))
        .prevent_stray_requests();
    let account = Account::factory().google().create().await?;

    app.post("/calendar-events")
        .from("/")
        .form([
            ("account_id", account.id.to_string().as_str()),
            ("title", "Study group"),
            ("date", "2027-01-15"),
            ("starts", "09:30"),
            ("ends", "10:30"),
            ("location", "Library"),
        ])
        .await
        .assert_redirect_to("/")
        .assert_valid(&["title", "account_id", "starts", "ends"]);

    http.assert_sent(|request| {
        request.method() == Method::POST
            && request.has_header("authorization", "Bearer access-token")
            && request.data()["summary"] == "Study group"
            && request.data()["start"] == json!({ "dateTime": "2027-01-15T14:30:00Z", "timeZone": "America/New_York" })
    });

    let event = CalendarEvent::first_where(CalendarEvent::uid.eq("g1"))
        .await?
        .expect("event saved");
    assert_eq!(event.account_id, account.id);
    assert_eq!(event.starts_at, "2027-01-15T14:30:00Z".parse()?);
    assert_eq!(event.url.as_deref(), Some("https://calendar.google.com/event?eid=g1"));

    Ok(())
}

#[laravel::test]
async fn all_day_events_can_be_added_to_an_outlook_calendar(app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "graph.microsoft.com/v1.0/me/events",
            json!({
                "id": "m1",
                "subject": "Holiday",
                "isAllDay": true,
                "start": { "dateTime": "2027-01-15T00:00:00.0000000", "timeZone": "UTC" },
                "end": { "dateTime": "2027-01-16T00:00:00.0000000", "timeZone": "UTC" },
            }),
        )
        .prevent_stray_requests();
    let account = Account::factory().microsoft().create().await?;

    app.post("/calendar-events")
        .from("/")
        .form([
            ("account_id", account.id.to_string().as_str()),
            ("title", "Holiday"),
            ("date", "2027-01-15"),
            ("all_day", "1"),
        ])
        .await
        .assert_redirect_to("/");

    http.assert_sent(|request| {
        request.data()["isAllDay"] == true
            && request.data()["start"] == json!({ "dateTime": "2027-01-15T00:00:00", "timeZone": "UTC" })
            && request.data()["end"] == json!({ "dateTime": "2027-01-16T00:00:00", "timeZone": "UTC" })
    });

    let event = CalendarEvent::first_where(CalendarEvent::uid.eq("m1"))
        .await?
        .expect("event saved");
    assert!(event.all_day);

    Ok(())
}

#[laravel::test]
async fn read_only_calendars_cannot_take_new_events(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let account = Account::factory()
        .with_feed("https://calendar.example.com/a.ics")
        .create()
        .await?;

    app.post("/calendar-events")
        .from("/")
        .form([
            ("account_id", account.id.to_string().as_str()),
            ("title", "Lunch"),
            ("date", "2027-01-15"),
            ("starts", "12:00"),
            ("ends", "13:00"),
        ])
        .await
        .assert_invalid(&["account_id"]);

    http.assert_nothing_sent();
    app.assert_database_count("calendar_events", 0).await;

    Ok(())
}

#[laravel::test]
async fn events_need_a_calendar_a_title_and_times_that_make_sense(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let account = Account::factory().google().create().await?;

    app.post("/calendar-events")
        .from("/")
        .form([("title", ""), ("date", "soon")])
        .await
        .assert_invalid(&["title", "date"]);

    app.post("/calendar-events")
        .from("/")
        .form([
            ("title", "Lunch"),
            ("date", "2027-01-15"),
            ("starts", "12:00"),
            ("ends", "13:00"),
        ])
        .await
        .assert_invalid(&["account_id"]);

    app.post("/calendar-events")
        .from("/")
        .form([
            ("account_id", account.id.to_string().as_str()),
            ("title", "Lunch"),
            ("date", "2027-01-15"),
        ])
        .await
        .assert_invalid(&["starts"]);

    app.post("/calendar-events")
        .from("/")
        .form([
            ("account_id", account.id.to_string().as_str()),
            ("title", "Lunch"),
            ("date", "2027-01-15"),
            ("starts", "13:00"),
            ("ends", "12:00"),
        ])
        .await
        .assert_invalid(&["ends"]);

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test(app = in_new_york)]
async fn events_can_be_edited_in_their_calendar(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("googleapis.com/calendar/*", google_event("g1", "Study group (moved)"));
    let account = Account::factory().google().create().await?;
    let event = create!(CalendarEvent::factory() { account: &account, uid: "g1", title: "Study group" }).await?;

    app.patch(format!("/calendar-events/{}", event.id))
        .from("/")
        .form([
            ("title", "Study group (moved)"),
            ("date", "2027-01-15"),
            ("starts", "09:30"),
            ("ends", "10:30"),
        ])
        .await
        .assert_redirect_to("/");

    http.assert_sent(|request| {
        request.method() == Method::PATCH && request.url().ends_with("/calendars/primary/events/g1")
    });

    let event = CalendarEvent::find_or_fail(event.id).await?;
    assert_eq!(event.title, "Study group (moved)");
    assert_eq!(event.location.as_deref(), Some("Library"));

    Ok(())
}

#[laravel::test]
async fn events_can_be_deleted_from_their_calendar(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("graph.microsoft.com/*", 204);
    let account = Account::factory().microsoft().create().await?;
    let event = create!(CalendarEvent::factory() { account: &account, uid: "m1" }).await?;

    app.delete(format!("/calendar-events/{}", event.id))
        .from("/")
        .await
        .assert_redirect_to("/");

    http.assert_sent(|request| request.method() == Method::DELETE && request.url().ends_with("/me/events/m1"));
    app.assert_model_missing(&event).await;

    Ok(())
}

#[laravel::test]
async fn synced_ical_events_stay_read_only(app: Application) -> laravel::Result<()> {
    let account = Account::factory()
        .with_feed("https://calendar.example.com/a.ics")
        .create()
        .await?;
    let event = CalendarEvent::factory()
        .for_(CalendarEvent::account, &account)
        .create()
        .await?;

    app.delete(format!("/calendar-events/{}", event.id))
        .from("/")
        .await
        .assert_invalid(&["account_id"]);

    app.assert_model_exists(&event).await;

    Ok(())
}

#[laravel::test(app = in_new_york)]
async fn an_expired_sign_in_is_refreshed_before_calling_the_calendar(app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "oauth2.googleapis.com/token",
            json!({ "access_token": "fresh-token", "expires_in": 3600 }),
        )
        .with("googleapis.com/calendar/*", google_event("g2", "Gym"));

    let expired = Token {
        access: "stale-token".to_owned(),
        refresh: Some("refresh-token".to_owned()),
        expires_at: Some(laravel::now().timestamp() - 5.minutes()),
        scopes: Vec::new(),
    };
    let account = Account::factory().google().create().oauth_token(expired).await?;

    app.post("/calendar-events")
        .from("/")
        .form([
            ("account_id", account.id.to_string().as_str()),
            ("title", "Gym"),
            ("date", "2027-01-15"),
            ("starts", "09:30"),
            ("ends", "10:30"),
        ])
        .await
        .assert_redirect_to("/");

    http.assert_sent(|request| {
        request.url().contains("oauth2.googleapis.com/token")
            && request.data()["grant_type"] == "refresh_token"
            && request.data()["client_id"] == "google-client"
    });
    http.assert_sent(|request| request.has_header("authorization", "Bearer fresh-token"));

    let account = Account::find_or_fail(account.id).await?;
    let token = account.oauth_token.as_deref().expect("token");
    assert_eq!(token.access, "fresh-token");
    assert_eq!(token.refresh.as_deref(), Some("refresh-token"));

    Ok(())
}

#[laravel::test]
async fn calendar_errors_are_shown_on_the_form(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("googleapis.com/*", 403);
    let account = Account::factory().google().create().await?;

    app.post("/calendar-events")
        .from("/")
        .form([
            ("account_id", account.id.to_string().as_str()),
            ("title", "Gym"),
            ("date", "2027-01-15"),
            ("all_day", "1"),
        ])
        .await
        .assert_invalid(&["title"]);

    app.assert_database_count("calendar_events", 0).await;

    Ok(())
}
