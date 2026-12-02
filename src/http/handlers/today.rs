use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::tz::TimeZone;
use laravel::time::{Timestamp, ZonedDateTime};
use serde::Serialize;

use crate::config::services::{Calendar, Jira, Linear};
use crate::http::handlers::accounts;
use crate::models::{Account, CalendarEvent, Task};
use crate::services::{IssueFeed, jira, linear};

#[laravel::query]
pub struct Day {
    pub date: Option<Date>,
}

#[derive(Serialize)]
struct AgendaItem {
    id: i64,
    account_id: i64,
    title: String,
    location: Option<String>,
    description: Option<String>,
    url: Option<String>,
    all_day: bool,
    starts_at: Timestamp,
    ends_at: Timestamp,
    time: String,
    /// The start date and clock times in the calendar's timezone, for prefilling the edit form.
    date: Date,
    starts: String,
    ends: String,
}

pub async fn show(
    calendar: Section<Calendar>,
    linear: Section<Linear>,
    jira: Section<Jira>,
    Query(day): Query<Day>,
) -> laravel::Result<Page> {
    let tz = calendar.tz();
    let today = laravel::now().with_time_zone(tz.clone()).date();
    let date = day.date.unwrap_or(today);

    let tasks = tasks_for(date, today).await?;
    let events = agenda(date, &tz).await?;
    let accounts: Vec<_> = Account::query()
        .order_by(Account::id)
        .get()
        .await?
        .iter()
        .map(accounts::summary)
        .collect();
    let (linear, jira) = ((*linear).clone(), (*jira).clone());

    Ok(inertia::render(
        "Today",
        props! {
            date,
            today,
            tasks,
            events,
            accounts,
            issues => inertia::defer(async move || {
                let (linear, jira) = tokio::join!(linear_feed(&linear), jira_feed(&jira));

                serde_json::json!({ "linear": linear, "jira": jira })
            }),
        },
    ))
}

async fn tasks_for(date: Date, today: Date) -> laravel::Result<Vec<Task>> {
    let due = Task::due_on.eq(date);
    let carried_over = Task::due_on.lt(date) & Task::completed_at.is_null();

    let tasks = if date == today {
        Task::query().filter(due | carried_over)
    } else {
        Task::query().filter(due)
    };

    tasks.order_by(Task::due_on).order_by(Task::id).get().await
}

async fn agenda(date: Date, tz: &TimeZone) -> laravel::Result<Vec<AgendaItem>> {
    let starts = date.to_zoned_datetime(tz.clone())?;
    let ends = starts.tomorrow()?.start_of_day()?;
    let (from, until) = (starts.timestamp(), ends.timestamp());

    let events = CalendarEvent::query()
        .filter(CalendarEvent::starts_at.lt(until))
        .filter(CalendarEvent::ends_at.gt(from) | CalendarEvent::starts_at.ge(from))
        .order_by(CalendarEvent::all_day.desc())
        .order_by(CalendarEvent::starts_at)
        .order_by(CalendarEvent::id)
        .get()
        .await?;

    Ok(events
        .into_iter()
        .map(|event| {
            let starts = event.starts_at.to_zoned_datetime(tz.clone());
            let ends = event.ends_at.to_zoned_datetime(tz.clone());

            AgendaItem {
                time: time_label(&event, tz),
                date: starts.date(),
                starts: starts.strftime("%H:%M").to_string(),
                ends: ends.strftime("%H:%M").to_string(),
                id: event.id,
                account_id: event.account_id,
                title: event.title,
                location: event.location,
                description: event.description,
                url: event.url,
                all_day: event.all_day,
                starts_at: event.starts_at,
                ends_at: event.ends_at,
            }
        })
        .collect())
}

fn time_label(event: &CalendarEvent, tz: &TimeZone) -> String {
    if event.all_day {
        return "All day".to_owned();
    }

    let clock = |at: Timestamp| -> ZonedDateTime { at.to_zoned_datetime(tz.clone()) };
    let (starts, ends) = (clock(event.starts_at), clock(event.ends_at));

    if starts == ends {
        return starts.strftime("%-I:%M %p").to_string();
    }

    format!("{} – {}", starts.strftime("%-I:%M"), ends.strftime("%-I:%M %p"))
}

async fn linear_feed(config: &Linear) -> IssueFeed {
    if !linear::is_connected(config) {
        return IssueFeed::disconnected();
    }

    IssueFeed::from_result(linear::assigned_issues(config).await)
}

async fn jira_feed(config: &Jira) -> IssueFeed {
    if !jira::is_connected(config) {
        return IssueFeed::disconnected();
    }

    IssueFeed::from_result(jira::assigned_issues(config).await)
}
