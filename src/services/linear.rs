use laravel::http::client;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::config::services::Linear;
use crate::services::Issue;

const ENDPOINT: &str = "https://api.linear.app/graphql";

const ASSIGNED_ISSUES: &str = r#"
query {
  viewer {
    assignedIssues(first: 50, orderBy: updatedAt, filter: { state: { type: { nin: ["completed", "canceled"] } } }) {
      nodes { identifier title url state { name } }
    }
  }
}"#;

const VIEWER_AND_TEAM: &str = "query { viewer { id } teams(first: 1) { nodes { id } } }";

const CREATE_ISSUE: &str = r#"
mutation($input: IssueCreateInput!) {
  issueCreate(input: $input) {
    issue { identifier title url state { name } }
  }
}"#;

#[derive(Deserialize)]
struct LinearIssue {
    identifier: String,
    title: String,
    url: String,
    state: LinearState,
}

#[derive(Deserialize)]
struct LinearState {
    name: String,
}

impl From<LinearIssue> for Issue {
    fn from(issue: LinearIssue) -> Self {
        Issue {
            key: issue.identifier,
            title: issue.title,
            status: issue.state.name,
            url: issue.url,
        }
    }
}

pub fn is_connected(config: &Linear) -> bool {
    config.api_key.is_some()
}

pub async fn assigned_issues(config: &Linear) -> laravel::Result<Vec<Issue>> {
    let data = graphql(config, ASSIGNED_ISSUES, json!({})).await?;
    let nodes: Vec<LinearIssue> = serde_json::from_value(data["viewer"]["assignedIssues"]["nodes"].clone())?;

    Ok(nodes.into_iter().map(Issue::from).collect())
}

pub async fn create(config: &Linear, title: &str) -> laravel::Result<Issue> {
    let context = graphql(config, VIEWER_AND_TEAM, json!({})).await?;

    let team_id = match &config.team_id {
        Some(team_id) => Value::from(team_id.as_str()),
        None => context["teams"]["nodes"][0]["id"].clone(),
    };

    if team_id.is_null() {
        return Err(laravel::Error::msg(
            "Linear: your workspace has no teams to add the issue to",
        ));
    }

    let input = json!({ "teamId": team_id, "title": title, "assigneeId": context["viewer"]["id"] });
    let data = graphql(config, CREATE_ISSUE, json!({ "input": input })).await?;
    let issue: LinearIssue = serde_json::from_value(data["issueCreate"]["issue"].clone())?;

    Ok(issue.into())
}

async fn graphql(config: &Linear, query: &str, variables: Value) -> laravel::Result<Value> {
    let Some(api_key) = &config.api_key else {
        return Err(laravel::Error::msg("Linear isn't connected: set LINEAR_API_KEY"));
    };

    let response = client::post(ENDPOINT)
        .header("authorization", api_key)
        .json(json!({ "query": query, "variables": variables }))
        .await?;

    let body: Value = response.json().unwrap_or_default();

    if let Some(message) = body["errors"][0]["message"].as_str() {
        return Err(laravel::Error::msg(format!("Linear: {message}")));
    }

    response.ensure_successful()?;

    Ok(body["data"].clone())
}
