use laravel::http::client;
use laravel::time::{Timestamp, ToSpan, civil, tz::TimeZone};
use serde_json::{Value, json};

use crate::services::calendars::{EventDraft, When};
use crate::services::ics::Occurrence;

const EVENTS: &str = "https://www.googleapis.com/calendar/v3/calendars/primary/events";

pub const SCOPES: [&str; 1] = ["https://www.googleapis.com/auth/calendar.events"];

pub async fn events(
    access: &str,
    from: Timestamp,
    until: Timestamp,
    tz: &TimeZone,
) -> laravel::Result<Vec<Occurrence>> {
    let mut occurrences = Vec::new();
    let mut page_token: Option<String> = None;

    loop {
        let mut request = client::get(EVENTS).token(access).ensure_successful().query(json!({
            "timeMin": from.to_string(),
            "timeMax": until.to_string(),
            "singleEvents": true,
            "orderBy": "startTime",
            "maxResults": 2500,
        }));

        if let Some(page_token) = &page_token {
            request = request.query([("pageToken", page_token)]);
        }

        let page: Value = request.await?.json()?;
        let items = page["items"].as_array().map(Vec::as_slice).unwrap_or_default();

        occurrences.extend(items.iter().filter_map(|item| occurrence(item, tz)));

        match page["nextPageToken"].as_str() {
            Some(next) => page_token = Some(next.to_owned()),
            None => return Ok(occurrences),
        }
    }
}

pub async fn create(access: &str, draft: &EventDraft, tz: &TimeZone) -> laravel::Result<Occurrence> {
    let created: Value = client::post(EVENTS)
        .token(access)
        .ensure_successful()
        .json(body(draft, tz))
        .await?
        .json()?;

    occurrence(&created, tz).ok_or_else(|| laravel::Error::msg("Google Calendar returned an event we couldn't read"))
}

pub async fn update(access: &str, id: &str, draft: &EventDraft, tz: &TimeZone) -> laravel::Result<Occurrence> {
    let updated: Value = client::patch(format!("{EVENTS}/{{id}}"))
        .url_parameters([("id", id)])
        .token(access)
        .ensure_successful()
        .json(body(draft, tz))
        .await?
        .json()?;

    occurrence(&updated, tz).ok_or_else(|| laravel::Error::msg("Google Calendar returned an event we couldn't read"))
}

pub async fn delete(access: &str, id: &str) -> laravel::Result<()> {
    let response = client::delete(format!("{EVENTS}/{{id}}"))
        .url_parameters([("id", id)])
        .token(access)
        .await?;

    // Already gone on Google's side is as good as deleted...
    if response.status() == 404 || response.status() == 410 {
        return Ok(());
    }

    response.ensure_successful()?;

    Ok(())
}

fn body(draft: &EventDraft, tz: &TimeZone) -> Value {
    let zone = tz.iana_name().unwrap_or("UTC");

    let (start, end) = match draft.when {
        When::AllDay(date) => (
            json!({ "date": date.to_string() }),
            json!({ "date": next_day(date).to_string() }),
        ),
        When::Timed { starts, ends } => (
            json!({ "dateTime": starts.to_string(), "timeZone": zone }),
            json!({ "dateTime": ends.to_string(), "timeZone": zone }),
        ),
    };

    json!({
        "summary": draft.title,
        "location": draft.location,
        "description": draft.description,
        "start": start,
        "end": end,
    })
}

fn occurrence(item: &Value, tz: &TimeZone) -> Option<Occurrence> {
    if item["status"] == "cancelled" {
        return None;
    }

    let all_day = item["start"]["date"].is_string();
    let instant = |value: &Value| -> Option<Timestamp> {
        match value["date"].as_str() {
            Some(date) => Some(
                date.parse::<civil::Date>()
                    .ok()?
                    .to_zoned_datetime(tz.clone())
                    .ok()?
                    .timestamp(),
            ),
            None => value["dateTime"].as_str()?.parse().ok(),
        }
    };

    let starts_at = instant(&item["start"])?;
    let ends_at = instant(&item["end"]).unwrap_or(starts_at);
    let text = |key: &str| item[key].as_str().filter(|value| !value.is_empty()).map(str::to_owned);

    Some(Occurrence {
        uid: item["id"].as_str()?.to_owned(),
        title: text("summary").unwrap_or_else(|| "(No title)".to_owned()),
        location: text("location"),
        description: text("description"),
        url: text("htmlLink"),
        starts_at,
        ends_at,
        all_day,
    })
}

fn next_day(date: civil::Date) -> civil::Date {
    date.checked_add(1.day()).unwrap_or(date)
}
