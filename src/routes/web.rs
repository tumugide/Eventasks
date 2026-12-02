use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{accounts, calendar_syncs, issues, tasks, today};

pub fn routes(route: &mut Router) {
    route.get("/", today::show);

    resource!(tasks::{store, update, destroy});
    resource!(accounts::{index, store, update, destroy});
    resource!(calendar_syncs::{store});
    resource!(issues::{store});

    route.fallback(async || laravel::abort(404));
}
