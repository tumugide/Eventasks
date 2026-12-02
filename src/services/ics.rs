use std::collections::HashSet;

use chrono::TimeZone as _;
use ical::IcalParser;
use ical::parser::ical::component::IcalEvent;
use ical::property::Property;
use laravel::time::{Span, Timestamp, ToSpan, civil, tz::TimeZone};
use rrule::RRuleSet;

const MAX_OCCURRENCES: u16 = 1000;

#[derive(Debug, Clone, PartialEq)]
pub struct Occurrence {
    pub uid: String,
    pub title: String,
    pub location: Option<String>,
    pub description: Option<String>,
    pub url: Option<String>,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub all_day: bool,
}

#[derive(Debug, thiserror::Error)]
#[error("the feed isn't a valid iCalendar file: {0}")]
pub struct InvalidFeed(String);

/// Every occurrence in the feed that overlaps `from..until`, with recurring events expanded.
///
/// Times without a known IANA timezone (floating times, all-day dates, Outlook's Windows zone
/// names) are read in `home`.
pub fn occurrences(
    feed: &str,
    from: Timestamp,
    until: Timestamp,
    home: &TimeZone,
) -> Result<Vec<Occurrence>, InvalidFeed> {
    let mut events = Vec::new();

    for calendar in IcalParser::new(feed.as_bytes()) {
        let calendar = calendar.map_err(|error| InvalidFeed(error.to_string()))?;
        events.extend(calendar.events);
    }

    let rescheduled: HashSet<(String, i64)> = events
        .iter()
        .filter_map(|event| {
            let instance = moment(property(event, "RECURRENCE-ID")?, home)?.instant()?;
            Some((text(event, "UID")?, instance.as_second()))
        })
        .collect();

    let mut occurrences: Vec<Occurrence> = events
        .iter()
        .filter(|event| text(event, "STATUS").as_deref() != Some("CANCELLED"))
        .flat_map(|event| expand(event, &rescheduled, from, until, home))
        .filter(|occurrence| overlaps(occurrence, from, until))
        .collect();

    occurrences.sort_by_key(|occurrence| occurrence.starts_at);

    Ok(occurrences)
}

fn expand(
    event: &IcalEvent,
    rescheduled: &HashSet<(String, i64)>,
    from: Timestamp,
    until: Timestamp,
    home: &TimeZone,
) -> Vec<Occurrence> {
    let Some(start) = property(event, "DTSTART").and_then(|dtstart| moment(dtstart, home)) else {
        return Vec::new();
    };

    let uid = text(event, "UID").unwrap_or_default();
    let length = length(event, &start, home);
    let is_instance = property(event, "RECURRENCE-ID").is_some();

    let starts = match text(event, "RRULE") {
        Some(rule) if !is_instance => {
            let excluded = excluded_instants(event, home);

            recurrences(&start, &rule, from, until, &length)
                .into_iter()
                .filter(|instant| !excluded.contains(&instant.as_second()))
                .filter(|instant| !rescheduled.contains(&(uid.clone(), instant.as_second())))
                .collect()
        }
        _ => start.instant().into_iter().collect::<Vec<_>>(),
    };

    let title = text(event, "SUMMARY").unwrap_or_else(|| "(No title)".to_owned());
    let location = text(event, "LOCATION").filter(|location| !location.is_empty());
    let description = text(event, "DESCRIPTION").filter(|description| !description.is_empty());
    let url = text(event, "URL");

    starts
        .into_iter()
        .filter_map(|starts_at| {
            let ends_at = starts_at
                .to_zoned_datetime(start.tz.clone())
                .checked_add(length)
                .ok()?
                .timestamp();

            Some(Occurrence {
                uid: uid.clone(),
                title: title.clone(),
                location: location.clone(),
                description: description.clone(),
                url: url.clone(),
                starts_at,
                ends_at,
                all_day: start.all_day,
            })
        })
        .collect()
}

fn recurrences(start: &Moment, rule: &str, from: Timestamp, until: Timestamp, length: &Span) -> Vec<Timestamp> {
    let zone = start.tz.iana_name().unwrap_or("UTC");
    let rule = rule_with_utc_until(rule, &start.tz);
    let definition = format!(
        "DTSTART;TZID={zone}:{}\nRRULE:{rule}",
        start.local.strftime("%Y%m%dT%H%M%S")
    );

    let Ok(set) = definition.parse::<RRuleSet>() else {
        return start.instant().into_iter().collect();
    };

    let earliest = from
        .to_zoned_datetime(start.tz.clone())
        .checked_sub(*length)
        .map_or(from, |zoned| zoned.timestamp());

    let (Some(after), Some(before)) = (chrono_time(earliest), chrono_time(until)) else {
        return Vec::new();
    };

    set.after(after)
        .before(before)
        .all(MAX_OCCURRENCES)
        .dates
        .iter()
        .filter_map(|date| Timestamp::from_second(date.timestamp()).ok())
        .collect()
}

// The rrule crate requires UNTIL in UTC whenever DTSTART has a timezone, which feeds often ignore...
fn rule_with_utc_until(rule: &str, tz: &TimeZone) -> String {
    rule.split(';')
        .map(|part| match part.strip_prefix("UNTIL=") {
            Some(value) if !value.ends_with('Z') => {
                let local = match civil::Date::strptime("%Y%m%d", value) {
                    Ok(date) => date.at(23, 59, 59, 0),
                    Err(_) => civil::DateTime::strptime("%Y%m%dT%H%M%S", value).unwrap_or_default(),
                };

                match local.to_zoned_datetime(tz.clone()) {
                    Ok(zoned) => format!("UNTIL={}", zoned.timestamp().strftime("%Y%m%dT%H%M%SZ")),
                    Err(_) => part.to_owned(),
                }
            }
            _ => part.to_owned(),
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn length(event: &IcalEvent, start: &Moment, home: &TimeZone) -> Span {
    if let Some(end) = property(event, "DTEND").and_then(|dtend| moment(dtend, home)) {
        let span = if start.all_day {
            end.local.date().since(start.local.date())
        } else {
            match (start.instant(), end.instant()) {
                (Some(starts_at), Some(ends_at)) => ends_at.since(starts_at),
                _ => Ok(Span::new()),
            }
        };

        return span.unwrap_or_default();
    }

    if let Some(duration) = text(event, "DURATION").and_then(|duration| duration.parse::<Span>().ok()) {
        return duration;
    }

    if start.all_day { 1.day() } else { Span::new() }
}

fn excluded_instants(event: &IcalEvent, home: &TimeZone) -> HashSet<i64> {
    event
        .properties
        .iter()
        .filter(|property| property.name.eq_ignore_ascii_case("EXDATE"))
        .flat_map(|exdate| {
            exdate
                .value
                .iter()
                .flat_map(|value| value.split(','))
                .filter_map(|value| {
                    let single = Property {
                        value: Some(value.to_owned()),
                        ..exdate.clone()
                    };
                    moment(&single, home)?.instant()
                })
        })
        .map(|instant| instant.as_second())
        .collect()
}

fn overlaps(occurrence: &Occurrence, from: Timestamp, until: Timestamp) -> bool {
    occurrence.starts_at < until && (occurrence.ends_at > from || occurrence.starts_at >= from)
}

/// A date or date-time value as written in the feed, along with the timezone it is in.
struct Moment {
    local: civil::DateTime,
    tz: TimeZone,
    all_day: bool,
}

impl Moment {
    fn instant(&self) -> Option<Timestamp> {
        self.local
            .to_zoned_datetime(self.tz.clone())
            .ok()
            .map(|zoned| zoned.timestamp())
    }
}

fn moment(property: &Property, home: &TimeZone) -> Option<Moment> {
    let value = property.value.as_deref()?.trim();

    if param(property, "VALUE").as_deref() == Some("DATE") || value.len() == 8 {
        let date = civil::Date::strptime("%Y%m%d", value).ok()?;

        return Some(Moment {
            local: date.at(0, 0, 0, 0),
            tz: home.clone(),
            all_day: true,
        });
    }

    let (value, tz) = match value.strip_suffix('Z') {
        Some(utc) => (utc, TimeZone::UTC),
        None => (
            value,
            param(property, "TZID")
                .and_then(|name| TimeZone::get(name.trim_matches('"')).ok())
                .unwrap_or_else(|| home.clone()),
        ),
    };

    let local = civil::DateTime::strptime("%Y%m%dT%H%M%S", value).ok()?;

    Some(Moment {
        local,
        tz,
        all_day: false,
    })
}

fn property<'a>(event: &'a IcalEvent, name: &str) -> Option<&'a Property> {
    event
        .properties
        .iter()
        .find(|property| property.name.eq_ignore_ascii_case(name))
}

fn text(event: &IcalEvent, name: &str) -> Option<String> {
    property(event, name)?.value.as_deref().map(unescape)
}

fn param(property: &Property, name: &str) -> Option<String> {
    property
        .params
        .as_ref()?
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .and_then(|(_, values)| values.first().cloned())
}

fn unescape(value: &str) -> String {
    let mut text = String::with_capacity(value.len());
    let mut chars = value.chars();

    while let Some(char) = chars.next() {
        if char != '\\' {
            text.push(char);
            continue;
        }

        match chars.next() {
            Some('n' | 'N') => text.push('\n'),
            Some(escaped) => text.push(escaped),
            None => {}
        }
    }

    text.trim().to_owned()
}

fn chrono_time(timestamp: Timestamp) -> Option<chrono::DateTime<rrule::Tz>> {
    rrule::Tz::UTC.timestamp_opt(timestamp.as_second(), 0).single()
}

#[cfg(test)]
mod tests {
    use laravel::time::ToSpan;

    use super::*;

    fn feed(events: &str) -> String {
        format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{events}END:VCALENDAR\r\n")
    }

    fn day(date: &str, tz: &TimeZone) -> (Timestamp, Timestamp) {
        let start = date
            .parse::<civil::Date>()
            .unwrap()
            .to_zoned_datetime(tz.clone())
            .unwrap()
            .timestamp();

        (
            start,
            start
                .to_zoned_datetime(tz.clone())
                .checked_add(1.day())
                .unwrap()
                .timestamp(),
        )
    }

    #[test]
    fn reads_single_and_all_day_events() {
        let tz = TimeZone::get("America/New_York").unwrap();
        let (from, until) = day("2026-12-02", &tz);

        let occurrences = occurrences(
            &feed(concat!(
                "BEGIN:VEVENT\r\nUID:a\r\nSUMMARY:Standup\\, daily\r\nLOCATION:Room 1\r\n",
                "DTSTART;TZID=America/New_York:20261202T090000\r\nDTEND;TZID=America/New_York:20261202T093000\r\nEND:VEVENT\r\n",
                "BEGIN:VEVENT\r\nUID:b\r\nSUMMARY:Holiday\r\nDTSTART;VALUE=DATE:20261202\r\nDTEND;VALUE=DATE:20261203\r\nEND:VEVENT\r\n",
                "BEGIN:VEVENT\r\nUID:c\r\nSUMMARY:Tomorrow\r\nDTSTART:20261203T150000Z\r\nEND:VEVENT\r\n",
            )),
            from,
            until,
            &tz,
        )
        .unwrap();

        assert_eq!(occurrences.len(), 2);
        assert_eq!(occurrences[0].title, "Holiday");
        assert!(occurrences[0].all_day);
        assert_eq!(occurrences[1].title, "Standup, daily");
        assert_eq!(occurrences[1].location.as_deref(), Some("Room 1"));
        assert_eq!(occurrences[1].starts_at, "2026-12-02T14:00:00Z".parse().unwrap());
        assert_eq!(occurrences[1].ends_at, "2026-12-02T14:30:00Z".parse().unwrap());
    }

    #[test]
    fn expands_recurring_events_with_exceptions() {
        let tz = TimeZone::get("Europe/London").unwrap();
        let (from, _) = day("2026-12-01", &tz);
        let (_, until) = day("2026-12-31", &tz);

        let occurrences = occurrences(
            &feed(concat!(
                "BEGIN:VEVENT\r\nUID:weekly\r\nSUMMARY:1:1\r\n",
                "DTSTART;TZID=Europe/London:20261103T100000\r\nDTEND;TZID=Europe/London:20261103T103000\r\n",
                "RRULE:FREQ=WEEKLY;BYDAY=TU;UNTIL=20261222\r\n",
                "EXDATE;TZID=Europe/London:20261208T100000\r\nEND:VEVENT\r\n",
                "BEGIN:VEVENT\r\nUID:weekly\r\nSUMMARY:1:1 (moved)\r\n",
                "RECURRENCE-ID;TZID=Europe/London:20261215T100000\r\n",
                "DTSTART;TZID=Europe/London:20261216T140000\r\nDTEND;TZID=Europe/London:20261216T143000\r\nEND:VEVENT\r\n",
            )),
            from,
            until,
            &tz,
        )
        .unwrap();

        let starts: Vec<String> = occurrences.iter().map(|o| o.starts_at.to_string()).collect();

        assert_eq!(
            starts,
            ["2026-12-01T10:00:00Z", "2026-12-16T14:00:00Z", "2026-12-22T10:00:00Z"]
        );
        assert_eq!(occurrences[1].title, "1:1 (moved)");
    }

    #[test]
    fn skips_cancelled_events_and_falls_back_for_unknown_zones() {
        let tz = TimeZone::get("America/Chicago").unwrap();
        let (from, until) = day("2026-12-02", &tz);

        let occurrences = occurrences(
            &feed(concat!(
                "BEGIN:VEVENT\r\nUID:x\r\nSTATUS:CANCELLED\r\nSUMMARY:Gone\r\nDTSTART:20261202T150000Z\r\nEND:VEVENT\r\n",
                "BEGIN:VEVENT\r\nUID:y\r\nSUMMARY:Outlook\r\nDTSTART;TZID=Central Standard Time:20261202T080000\r\n",
                "DURATION:PT45M\r\nEND:VEVENT\r\n",
            )),
            from,
            until,
            &tz,
        )
        .unwrap();

        assert_eq!(occurrences.len(), 1);
        assert_eq!(occurrences[0].starts_at, "2026-12-02T14:00:00Z".parse().unwrap());
        assert_eq!(occurrences[0].ends_at, "2026-12-02T14:45:00Z".parse().unwrap());
    }
}
