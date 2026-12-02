use laravel::config::Section;
use laravel::time::tz::TimeZone;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Calendar {
    /// The IANA timezone that decides where "today" starts and ends.
    #[env("CALENDAR_TIMEZONE", default = "UTC")]
    pub timezone: String,
}

impl Calendar {
    pub fn tz(&self) -> TimeZone {
        TimeZone::get(&self.timezone).unwrap_or(TimeZone::UTC)
    }
}

#[derive(Debug, Clone, Section)]
pub struct Linear {
    /// A personal API key from Linear's Settings → Security & access.
    #[env("LINEAR_API_KEY")]
    pub api_key: Option<String>,

    /// The team new issues go to; defaults to your first team.
    #[env("LINEAR_TEAM_ID")]
    pub team_id: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Jira {
    /// Your site, such as `https://acme.atlassian.net`.
    #[env("JIRA_BASE_URL")]
    pub base_url: Option<String>,

    #[env("JIRA_EMAIL")]
    pub email: Option<String>,

    /// An API token from id.atlassian.com → Security.
    #[env("JIRA_API_TOKEN")]
    pub api_token: Option<String>,

    /// The project key new issues go to, such as `OPS`.
    #[env("JIRA_PROJECT_KEY")]
    pub project_key: Option<String>,

    #[env("JIRA_ISSUE_TYPE", default = "Task")]
    pub issue_type: String,
}
