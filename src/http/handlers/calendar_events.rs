use laravel::config::Section;
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::{Date, Time};
use laravel::time::tz::TimeZone;
use laravel::validation::invalid;

use crate::config::services::Calendar;
use crate::models::{Account, CalendarEvent};
use crate::services::calendars::{self, EventDraft, When};

#[laravel::input]
#[validate(anyone)]
pub struct EventForm {
    /// The calendar a new event goes to; editing an event keeps its calendar.
    #[validate(exists(Account::id))]
    pub account_id: Option<i64>,
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub date: Date,
    #[serde(default)]
    pub all_day: bool,
    pub starts: Option<Time>,
    pub ends: Option<Time>,
    #[validate(max_length(255))]
    pub location: Option<String>,
    #[validate(max_length(5000))]
    pub description: Option<String>,
}

impl EventForm {
    fn draft(self, tz: &TimeZone) -> laravel::Result<EventDraft> {
        let when = if self.all_day {
            When::AllDay(self.date)
        } else {
            let (Some(starts), Some(ends)) = (self.starts, self.ends) else {
                invalid!(starts => "Add a start and end time, or make it an all-day event.");
            };

            if ends <= starts {
                invalid!(ends => "The event has to end after it starts.");
            }

            When::Timed {
                starts: self.date.to_datetime(starts).to_zoned_datetime(tz.clone())?.timestamp(),
                ends: self.date.to_datetime(ends).to_zoned_datetime(tz.clone())?.timestamp(),
            }
        };

        Ok(EventDraft {
            title: self.title,
            location: self.location,
            description: self.description,
            when,
        })
    }
}

pub async fn store(calendar: Section<Calendar>, Valid(form): Valid<EventForm>) -> laravel::Result<Redirect> {
    let Some(account_id) = form.account_id else {
        invalid!(account_id => "Choose a calendar for the event.");
    };

    let mut account = writable(account_id).await?;
    let tz = calendar.tz();
    let draft = form.draft(&tz)?;

    let occurrence = match calendars::create(&mut account, &draft, &tz).await {
        Ok(occurrence) => occurrence,
        Err(error) => invalid!(title => error.to_string()),
    };

    create!(CalendarEvent {
        account_id: account.id,
        uid: occurrence.uid,
        title: occurrence.title,
        location: occurrence.location,
        description: occurrence.description,
        url: occurrence.url,
        starts_at: occurrence.starts_at,
        ends_at: occurrence.ends_at,
        all_day: occurrence.all_day,
    })
    .await?;

    inertia::flash("toast", format!("Added to {}", account.name))?;

    Ok(Redirect::back())
}

pub async fn update(
    mut event: CalendarEvent,
    calendar: Section<Calendar>,
    Valid(form): Valid<EventForm>,
) -> laravel::Result<Redirect> {
    let mut account = writable(event.account_id).await?;
    let tz = calendar.tz();
    let draft = form.draft(&tz)?;

    let occurrence = match calendars::update(&mut account, &event.uid, &draft, &tz).await {
        Ok(occurrence) => occurrence,
        Err(error) => invalid!(title => error.to_string()),
    };

    update!(event {
        title: occurrence.title,
        location: occurrence.location,
        description: occurrence.description,
        url: occurrence.url,
        starts_at: occurrence.starts_at,
        ends_at: occurrence.ends_at,
        all_day: occurrence.all_day,
    })
    .await?;

    inertia::flash("toast", "Event updated")?;

    Ok(Redirect::back())
}

pub async fn destroy(event: CalendarEvent) -> laravel::Result<Redirect> {
    let mut account = writable(event.account_id).await?;

    if let Err(error) = calendars::delete(&mut account, &event.uid).await {
        invalid!(title => error.to_string());
    }

    event.delete().await?;
    inertia::flash("toast", "Event deleted")?;

    Ok(Redirect::back())
}

async fn writable(account_id: i64) -> laravel::Result<Account> {
    let account = Account::find_or_fail(account_id).await?;

    if !account.is_writable() {
        invalid!(account_id => format!("{} is read-only. Connect it with Google or Microsoft to change its events.", account.name));
    }

    Ok(account)
}
