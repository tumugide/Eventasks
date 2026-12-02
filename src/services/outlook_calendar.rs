use laravel::http::client::{self, PendingRequest};
use laravel::time::{Timestamp, ToSpan, civil, tz::TimeZone};
use serde_json::{Value, json};

use crate::services::calendars::{EventDraft, When};
use crate::services::ics::Occurrence;

const GRAPH: &str = "https://graph.microsoft.com/v1.0/me";

const FIELDS: &str = "id,subject,location,bodyPreview,start,end,isAllDay,isCancelled,webLink";

pub const SCOPES: [&str; 2] = ["Calendars.ReadWrite", "offline_access"];

pub async fn events(
    access: &str,
    from: Timestamp,
    until: Timestamp,
    tz: &TimeZone,
) -> laravel::Result<Vec<Occurrence>> {
    let mut occurrences = Vec::new();

    let mut page: Value = graph(client::get(format!("{GRAPH}/calendarView")), access)
        .query([
            ("startDateTime", from.to_string().as_str()),
            ("endDateTime", until.to_string().as_str()),
            ("$select", FIELDS),
            ("$top", "250"),
        ])
        .await?
        .json()?;

    loop {
        let items = page["value"].as_array().map(Vec::as_slice).unwrap_or_default();
        occurrences.extend(items.iter().filter_map(|item| occurrence(item, tz)));

        let Some(next) = page["@odata.nextLink"].as_str() else {
            return Ok(occurrences);
        };

        page = graph(client::get(next), access).await?.json()?;
    }
}

pub async fn create(access: &str, draft: &EventDraft, tz: &TimeZone) -> laravel::Result<Occurrence> {
    let created: Value = graph(client::post(format!("{GRAPH}/events")), access)
        .json(body(draft))
        .await?
        .json()?;

    occurrence(&created, tz).ok_or_else(|| laravel::Error::msg("Outlook returned an event we couldn't read"))
}

pub async fn update(access: &str, id: &str, draft: &EventDraft, tz: &TimeZone) -> laravel::Result<Occurrence> {
    let updated: Value = graph(client::patch(format!("{GRAPH}/events/{{id}}")), access)
        .url_parameters([("id", id)])
        .json(body(draft))
        .await?
        .json()?;

    occurrence(&updated, tz).ok_or_else(|| laravel::Error::msg("Outlook returned an event we couldn't read"))
}

pub async fn delete(access: &str, id: &str) -> laravel::Result<()> {
    let response = client::delete(format!("{GRAPH}/events/{{id}}"))
        .url_parameters([("id", id)])
        .token(access)
        .await?;

    if response.status() == 404 {
        return Ok(());
    }

    response.ensure_successful()?;

    Ok(())
}

// Graph returns times in the zone named by this header, and its all-day events run midnight to midnight there...
fn graph(request: PendingRequest, access: &str) -> PendingRequest {
    request
        .token(access)
        .header("prefer", "outlook.timezone=\"UTC\"")
        .ensure_successful()
}

fn body(draft: &EventDraft) -> Value {
    let (all_day, starts, ends) = match draft.when {
        When::AllDay(date) => (
            true,
            date.at(0, 0, 0, 0),
            date.checked_add(1.day()).unwrap_or(date).at(0, 0, 0, 0),
        ),
        When::Timed { starts, ends } => (false, utc(starts), utc(ends)),
    };

    json!({
        "subject": draft.title,
        "location": { "displayName": draft.location.as_deref().unwrap_or_default() },
        "body": { "contentType": "text", "content": draft.description.as_deref().unwrap_or_default() },
        "isAllDay": all_day,
        "start": { "dateTime": starts.strftime("%Y-%m-%dT%H:%M:%S").to_string(), "timeZone": "UTC" },
        "end": { "dateTime": ends.strftime("%Y-%m-%dT%H:%M:%S").to_string(), "timeZone": "UTC" },
    })
}

fn occurrence(item: &Value, tz: &TimeZone) -> Option<Occurrence> {
    if item["isCancelled"] == true {
        return None;
    }

    let all_day = item["isAllDay"] == true;
    let instant = |value: &Value| -> Option<Timestamp> {
        let local: civil::DateTime = value["dateTime"].as_str()?.parse().ok()?;

        if all_day {
            local
                .date()
                .to_zoned_datetime(tz.clone())
                .ok()
                .map(|zoned| zoned.timestamp())
        } else {
            local
                .to_zoned_datetime(TimeZone::UTC)
                .ok()
                .map(|zoned| zoned.timestamp())
        }
    };

    let starts_at = instant(&item["start"])?;
    let ends_at = instant(&item["end"]).unwrap_or(starts_at);
    let text = |value: &Value| value.as_str().filter(|text| !text.is_empty()).map(str::to_owned);

    Some(Occurrence {
        uid: item["id"].as_str()?.to_owned(),
        title: text(&item["subject"]).unwrap_or_else(|| "(No title)".to_owned()),
        location: text(&item["location"]["displayName"]),
        description: text(&item["bodyPreview"]),
        url: text(&item["webLink"]),
        starts_at,
        ends_at,
        all_day,
    })
}

fn utc(at: Timestamp) -> civil::DateTime {
    at.to_zoned_datetime(TimeZone::UTC).datetime()
}
