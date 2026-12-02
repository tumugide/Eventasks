use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::{Timestamp, ToSpan};

use crate::models::Account;

#[model]
pub struct CalendarEvent {
    pub id: i64,
    pub account_id: i64,
    pub uid: String,
    pub title: String,
    pub location: Option<String>,
    pub description: Option<String>,
    pub url: Option<String>,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    #[default]
    pub all_day: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub account: BelongsTo<Account>,
}

#[factory(CalendarEvent)]
pub struct CalendarEventFactory;

impl CalendarEventFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<CalendarEvent> {
        let starts_at = laravel::now().timestamp();

        create!(CalendarEvent {
            account: Account::factory(),
            uid: fake.uuid().to_string(),
            title: fake.sentence(),
            starts_at,
            ends_at: starts_at + 1.hour(),
        })
    }

    pub fn between(self, starts_at: Timestamp, ends_at: Timestamp) -> Self {
        self.state(move |event, _| event.starts_at(starts_at).ends_at(ends_at))
    }
}
