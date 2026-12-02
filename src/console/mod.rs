mod inspire;

use laravel::schedule::{self, Schedule};

use crate::jobs::SyncCalendar;
use crate::models::Account;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.call(sync_calendars).every_fifteen_minutes();
}

pub async fn sync_calendars() -> laravel::Result<()> {
    let accounts = Account::query().filter(Account::feed_url.is_not_null()).get().await?;

    for account in accounts {
        SyncCalendar { account }.dispatch().await?;
    }

    Ok(())
}
