use laravel::inertia;
use laravel::prelude::*;

use crate::jobs::SyncCalendar;
use crate::models::Account;

pub async fn store() -> laravel::Result<Redirect> {
    let accounts = Account::query().filter(Account::feed_url.is_not_null()).get().await?;

    for account in accounts {
        SyncCalendar { account }.dispatch_sync().await?;
    }

    inertia::flash("toast", "Calendars synced")?;

    Ok(Redirect::back())
}
