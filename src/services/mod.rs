pub mod calendars;
pub mod google_calendar;
pub mod ics;
pub mod jira;
pub mod linear;
pub mod outlook_calendar;

use serde::Serialize;

/// An issue from Linear or Jira, shaped the same way for the Today page.
#[derive(Debug, Clone, Serialize)]
pub struct Issue {
    pub key: String,
    pub title: String,
    pub status: String,
    pub url: String,
}

/// One tracker's column on the Today page: whether it's set up, its issues, or why they failed to load.
#[derive(Debug, Clone, Serialize)]
pub struct IssueFeed {
    pub connected: bool,
    pub issues: Vec<Issue>,
    pub error: Option<String>,
}

impl IssueFeed {
    pub fn disconnected() -> Self {
        Self {
            connected: false,
            issues: Vec::new(),
            error: None,
        }
    }

    pub fn from_result(result: laravel::Result<Vec<Issue>>) -> Self {
        match result {
            Ok(issues) => Self {
                connected: true,
                issues,
                error: None,
            },
            Err(error) => {
                tracing::warn!(%error, "Couldn't load tracker issues");
                Self {
                    connected: true,
                    issues: Vec::new(),
                    error: Some(error.to_string()),
                }
            }
        }
    }
}
