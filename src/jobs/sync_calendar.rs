use laravel::config::Section;
use laravel::db;
use laravel::http::client;
use laravel::model::{row, update};
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use laravel::time::{Timestamp, tz::TimeZone};

use crate::config::services::Calendar;
use crate::models::{Account, CalendarEvent, CalendarProvider};
use crate::services::calendars;
use crate::services::ics::{self, Occurrence};

#[derive(Queueable)]
pub struct SyncCalendar {
    pub account: Account,
}

#[job]
impl SyncCalendar {
    async fn handle(self, calendar: Section<Calendar>) -> laravel::Result<()> {
        let mut account = self.account;

        if !account.is_connected() {
            return Ok(());
        }

        let tz = calendar.tz();
        let today = laravel::now().with_time_zone(tz.clone()).start_of_day()?;
        let (from, until) = (today.minus(7.days()).timestamp(), today.plus(60.days()).timestamp());

        let occurrences = match account.provider {
            CalendarProvider::Ics => match account.feed_url.as_ref().map(|url| url.to_string()) {
                Some(feed_url) => download(&feed_url, from, until, &tz).await,
                None => return Ok(()),
            },
            _ => calendars::events(&mut account, from, until, &tz)
                .await
                .map_err(|error| error.to_string()),
        };

        match occurrences {
            Ok(occurrences) => {
                replace_events(&account, &occurrences).await?;
                update!(account {
                    synced_at: laravel::now(),
                    sync_error: None::<String>
                })
                .await?;
            }
            Err(error) => {
                update!(account { sync_error: error }).await?;
            }
        }

        Ok(())
    }
}

async fn download(url: &str, from: Timestamp, until: Timestamp, tz: &TimeZone) -> Result<Vec<Occurrence>, String> {
    let url = url.replacen("webcal://", "https://", 1);

    let response = client::get(&url)
        .ensure_successful()
        .await
        .map_err(|error| format!("Couldn't download the calendar: {error}"))?;

    ics::occurrences(&response.text(), from, until, tz).map_err(|error| error.to_string())
}

async fn replace_events(account: &Account, occurrences: &[Occurrence]) -> laravel::Result<()> {
    db::transaction(async |_| {
        CalendarEvent::query()
            .filter(CalendarEvent::account_id.eq(account.id))
            .delete()
            .await?;

        for chunk in occurrences.chunks(500) {
            let rows = chunk.iter().map(|occurrence| {
                row!(CalendarEvent {
                    account_id: account.id,
                    uid: &occurrence.uid,
                    title: &occurrence.title,
                    location: occurrence.location.clone(),
                    description: occurrence.description.clone(),
                    url: occurrence.url.clone(),
                    starts_at: occurrence.starts_at,
                    ends_at: occurrence.ends_at,
                    all_day: occurrence.all_day,
                })
            });

            CalendarEvent::insert(rows).await?;
        }

        Ok(())
    })
    .await
}
