use laravel::config::Section;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

use crate::config::services::{Jira, Linear};
use crate::services::{jira, linear};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Tracker {
    Linear,
    Jira,
}

#[laravel::input]
#[validate(anyone)]
pub struct NewIssue {
    #[validate(required)]
    pub tracker: Tracker,
    #[validate(required, max_length(255))]
    pub title: String,
}

pub async fn store(
    linear: Section<Linear>,
    jira: Section<Jira>,
    Valid(input): Valid<NewIssue>,
) -> laravel::Result<Redirect> {
    let created = match input.tracker {
        Tracker::Linear => linear::create(&linear, &input.title).await,
        Tracker::Jira => jira::create(&jira, &input.title).await,
    };

    match created {
        Ok(issue) => inertia::flash("toast", format!("Created {}", issue.key))?,
        Err(error) => invalid!(title => error.to_string()),
    }

    Ok(Redirect::back())
}
