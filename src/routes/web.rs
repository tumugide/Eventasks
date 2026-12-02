use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{account_connections, accounts, calendar_events, calendar_syncs, issues, tasks, today};

pub fn routes(route: &mut Router) {
    route.get("/", today::show);

    resource!(tasks::{store, update, destroy});
    resource!(calendar_events::{store, update, destroy});
    resource!(accounts::{index, store, update, destroy});
    resource!(calendar_syncs::{store});
    resource!(issues::{store});

    route.get("/accounts/{account}/connect/{provider}", account_connections::create);
    route.get("/auth/{provider}/callback", account_connections::store);
    route.delete("/accounts/{account}/connection", account_connections::destroy);

    route.fallback(async || laravel::abort(404));
}
