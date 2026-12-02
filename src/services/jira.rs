use laravel::http::client::{self, PendingRequest};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::config::services::Jira;
use crate::services::Issue;

#[derive(Deserialize)]
struct SearchResults {
    issues: Vec<JiraIssue>,
}

#[derive(Deserialize)]
struct JiraIssue {
    key: String,
    fields: JiraFields,
}

#[derive(Deserialize)]
struct JiraFields {
    summary: String,
    status: JiraStatus,
}

#[derive(Deserialize)]
struct JiraStatus {
    name: String,
}

pub fn is_connected(config: &Jira) -> bool {
    api(config).is_some()
}

pub async fn assigned_issues(config: &Jira) -> laravel::Result<Vec<Issue>> {
    let Some(jira) = api(config) else {
        return Err(not_connected());
    };

    let results: SearchResults = jira
        .get("/rest/api/3/search/jql")
        .query([
            (
                "jql",
                "assignee = currentUser() AND statusCategory != Done ORDER BY updated DESC",
            ),
            ("fields", "summary,status"),
            ("maxResults", "50"),
        ])
        .await?
        .json()?;

    Ok(results
        .issues
        .into_iter()
        .map(|issue| Issue {
            url: browse_url(config, &issue.key),
            key: issue.key,
            title: issue.fields.summary,
            status: issue.fields.status.name,
        })
        .collect())
}

pub async fn create(config: &Jira, title: &str) -> laravel::Result<Issue> {
    let (Some(jira), Some(project_key)) = (api(config), &config.project_key) else {
        return Err(not_connected());
    };

    let me: Value = jira.get("/rest/api/3/myself").await?.json()?;

    let created: Value = jira
        .post("/rest/api/3/issue")
        .json(json!({
            "fields": {
                "project": { "key": project_key },
                "summary": title,
                "issuetype": { "name": config.issue_type },
                "assignee": { "id": me["accountId"] },
            }
        }))
        .await?
        .json()?;

    let key = created["key"].as_str().unwrap_or_default().to_owned();

    Ok(Issue {
        url: browse_url(config, &key),
        key,
        title: title.to_owned(),
        status: "To Do".to_owned(),
    })
}

fn api(config: &Jira) -> Option<PendingRequest> {
    let (Some(base_url), Some(email), Some(token)) = (&config.base_url, &config.email, &config.api_token) else {
        return None;
    };

    Some(
        client::base_url(base_url.trim_end_matches('/'))
            .basic_auth(email, token)
            .accept_json()
            .ensure_successful(),
    )
}

fn browse_url(config: &Jira, key: &str) -> String {
    format!(
        "{}/browse/{key}",
        config.base_url.as_deref().unwrap_or_default().trim_end_matches('/')
    )
}

fn not_connected() -> laravel::Error {
    laravel::Error::msg("Jira isn't connected: set JIRA_BASE_URL, JIRA_EMAIL, JIRA_API_TOKEN and JIRA_PROJECT_KEY")
}
