use app::models::{Account, CalendarEvent, Task};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::Date;

#[laravel::test]
async fn today_shows_todays_tasks_and_carries_over_unfinished_ones(app: Application) -> laravel::Result<()> {
    let today = laravel::time::today();

    create!(Task::factory() { title: "Today", due_on: today }).await?;
    create!(Task::factory() { title: "Left over", due_on: today.yesterday()? }).await?;
    Task::factory().due_on(today.yesterday()?).completed().create().await?;
    Task::factory().due_on(today.tomorrow()?).create().await?;

    app.get("/")
        .await
        .assert_inertia()
        .component("Today")
        .equals("date", today.to_string())
        .has_count("tasks", 2)
        .first("tasks", |task| task.equals("title", "Left over").etc());

    Ok(())
}

#[laravel::test]
async fn other_days_only_show_their_own_tasks(app: Application) -> laravel::Result<()> {
    let date: Date = "2027-01-15".parse()?;

    create!(Task::factory() { title: "Dentist", due_on: date }).await?;
    Task::factory().due_on(date.yesterday()?).create().await?;

    app.get("/?date=2027-01-15")
        .await
        .assert_inertia()
        .equals("date", "2027-01-15")
        .has_count("tasks", 1)
        .first("tasks", |task| task.equals("title", "Dentist").etc());

    Ok(())
}

#[laravel::test]
async fn today_merges_events_from_every_account(app: Application) -> laravel::Result<()> {
    let day: Date = "2027-01-15".parse()?;
    let at = |hour: i8| day.at(hour, 0, 0, 0).in_tz("UTC").unwrap().timestamp();
    let next_day = |hour: i8| {
        day.tomorrow()
            .unwrap()
            .at(hour, 0, 0, 0)
            .in_tz("UTC")
            .unwrap()
            .timestamp()
    };

    let work = create!(Account::factory() { name: "Work 1" }).await?;
    let school = create!(Account::factory() { name: "School" }).await?;

    create!(CalendarEvent::factory() { account: &work, title: "Standup", starts_at: at(9), ends_at: at(10) }).await?;
    create!(CalendarEvent::factory() { account: &school, title: "Lecture", starts_at: at(13), ends_at: at(15) })
        .await?;
    create!(CalendarEvent::factory() { account: &school, title: "Next day", starts_at: next_day(1), ends_at: next_day(2) })
        .await?;

    app.get("/?date=2027-01-15")
        .await
        .assert_inertia()
        .has_count("accounts", 2)
        .has_count("events", 2)
        .first("events", |event| {
            event
                .equals("title", "Standup")
                .equals("account_id", work.id)
                .equals("time", "9:00 – 10:00 AM")
                .equals("date", "2027-01-15")
                .equals("starts", "09:00")
                .equals("ends", "10:00")
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn issues_load_after_the_page_and_report_unconnected_trackers(app: Application) {
    let http = client::fake();

    app.get("/")
        .await
        .assert_inertia()
        .missing("issues")
        .deferred("default", &["issues"])
        .load_deferred_props()
        .await
        .equals("issues.linear.connected", false)
        .equals("issues.jira.connected", false);

    http.assert_nothing_sent();
}
