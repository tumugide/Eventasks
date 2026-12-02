use app::models::{Account, CalendarEvent};
use laravel::http::client;
use laravel::testing::prelude::*;

fn feed(summary: &str) -> String {
    let start = laravel::now().timestamp().strftime("%Y%m%dT%H%M%SZ");

    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:{summary}\r\nSUMMARY:{summary}\r\nDTSTART:{start}\r\nDURATION:PT1H\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

#[laravel::test]
async fn syncing_replaces_each_accounts_events_with_its_feed(app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with("calendar.example.com/personal.ics", feed("Gym"))
        .with("calendar.example.com/work.ics", feed("Planning"))
        .prevent_stray_requests();

    let personal = Account::factory()
        .with_feed("https://calendar.example.com/personal.ics")
        .create()
        .await?;
    let work = Account::factory()
        .with_feed("webcal://calendar.example.com/work.ics")
        .create()
        .await?;
    Account::factory().create().await?;
    CalendarEvent::factory()
        .for_(CalendarEvent::account, &personal)
        .create()
        .await?;

    app.post("/calendar-syncs").from("/").await.assert_redirect_to("/");

    http.assert_sent_count(2);

    let titles = CalendarEvent::query()
        .order_by(CalendarEvent::account_id)
        .pluck(CalendarEvent::title)
        .await?;
    assert_eq!(titles, ["Gym", "Planning"]);

    let work = Account::find_or_fail(work.id).await?;
    assert!(work.synced_at.is_some());
    assert!(work.sync_error.is_none());

    Ok(())
}

#[laravel::test]
async fn a_broken_feed_is_reported_on_its_account_and_keeps_old_events(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("calendar.example.com/*", 404);

    let account = Account::factory()
        .with_feed("https://calendar.example.com/gone.ics")
        .create()
        .await?;
    let event = CalendarEvent::factory()
        .for_(CalendarEvent::account, &account)
        .create()
        .await?;

    app.post("/calendar-syncs").from("/").await.assert_redirect_to("/");

    let account = Account::find_or_fail(account.id).await?;
    assert!(account.sync_error.unwrap().contains("Couldn't download"));
    app.assert_model_exists(&event).await;

    Ok(())
}

#[laravel::test]
async fn the_schedule_queues_a_sync_for_each_connected_account(_app: Application) -> laravel::Result<()> {
    let queue = laravel::queue::fake();

    Account::factory()
        .with_feed("https://calendar.example.com/a.ics")
        .create()
        .await?;
    Account::factory()
        .with_feed("https://calendar.example.com/b.ics")
        .create()
        .await?;
    Account::factory().create().await?;

    app::console::sync_calendars().await?;

    queue.assert_pushed_times::<app::jobs::SyncCalendar>(2);

    Ok(())
}
