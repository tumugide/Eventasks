use laravel::http::Method;
use laravel::http::client;
use laravel::testing::prelude::*;

fn connected() -> Application {
    app::testing::configure()
        .with_env("LINEAR_API_KEY", "lin_api_test")
        .with_env("JIRA_BASE_URL", "https://acme.atlassian.net")
        .with_env("JIRA_EMAIL", "me@acme.test")
        .with_env("JIRA_API_TOKEN", "secret")
        .with_env("JIRA_PROJECT_KEY", "OPS")
        .create()
}

#[laravel::test(app = connected)]
async fn the_today_page_lists_assigned_issues_from_both_trackers(app: Application) {
    let _http = client::fake()
        .with(
            "api.linear.app/graphql",
            json!({ "data": { "viewer": { "assignedIssues": { "nodes": [
                { "identifier": "ENG-1", "title": "Fix login", "url": "https://linear.app/acme/issue/ENG-1", "state": { "name": "In Progress" } }
            ] } } } }),
        )
        .with(
            "acme.atlassian.net/rest/api/3/search/jql*",
            json!({ "issues": [{ "key": "OPS-7", "fields": { "summary": "Rotate keys", "status": { "name": "To Do" } } }] }),
        )
        .prevent_stray_requests();

    app.get("/")
        .await
        .assert_inertia()
        .load_deferred_props()
        .await
        .equals("issues.linear.issues.0.key", "ENG-1")
        .equals("issues.jira.issues.0.key", "OPS-7")
        .equals("issues.jira.issues.0.url", "https://acme.atlassian.net/browse/OPS-7");
}

#[laravel::test(app = connected)]
async fn a_failing_tracker_shows_its_error_without_breaking_the_page(app: Application) {
    let _http = client::fake()
        .with(
            "api.linear.app/*",
            json!({ "errors": [{ "message": "Authentication required" }] }),
        )
        .with("acme.atlassian.net/*", json!({ "issues": [] }));

    app.get("/")
        .await
        .assert_inertia()
        .load_deferred_props()
        .await
        .equals("issues.linear.error", "Linear: Authentication required")
        .has_count("issues.jira.issues", 0);
}

#[laravel::test(app = connected)]
async fn issues_can_be_created_in_linear(app: Application) {
    let http = client::fake().with("api.linear.app/graphql", |request: &client::Request| {
        if request.data()["query"].as_str().unwrap_or_default().contains("issueCreate") {
            json!({ "data": { "issueCreate": { "issue": {
                "identifier": "ENG-2", "title": "Write docs", "url": "https://linear.app/acme/issue/ENG-2", "state": { "name": "Todo" }
            } } } })
        } else {
            json!({ "data": { "viewer": { "id": "user-1" }, "teams": { "nodes": [{ "id": "team-1" }] } } })
        }
    });

    app.post("/issues")
        .from("/")
        .form([("tracker", "linear"), ("title", "Write docs")])
        .await
        .assert_redirect_to("/");

    http.assert_sent(|request| {
        request.has_header("authorization", "lin_api_test")
            && request.data()["variables"]["input"]
                == json!({ "teamId": "team-1", "title": "Write docs", "assigneeId": "user-1" })
    });
}

#[laravel::test(app = connected)]
async fn issues_can_be_created_in_jira(app: Application) {
    let http = client::fake()
        .with("acme.atlassian.net/rest/api/3/myself", json!({ "accountId": "abc" }))
        .with(
            "acme.atlassian.net/rest/api/3/issue",
            json!({ "id": "1", "key": "OPS-8" }),
        )
        .prevent_stray_requests();

    app.post("/issues")
        .from("/")
        .form([("tracker", "jira"), ("title", "Renew cert")])
        .await
        .assert_redirect_to("/");

    http.assert_sent(|request| {
        request.method() == Method::POST
            && request.data()["fields"]
                == json!({
                    "project": { "key": "OPS" },
                    "summary": "Renew cert",
                    "issuetype": { "name": "Task" },
                    "assignee": { "id": "abc" },
                })
    });
}

#[laravel::test]
async fn creating_an_issue_in_an_unconnected_tracker_explains_how_to_connect(app: Application) {
    let http = client::fake();

    app.post("/issues")
        .from("/")
        .form([("tracker", "jira"), ("title", "Renew cert")])
        .await
        .assert_invalid_messages(&[("title", "JIRA_API_TOKEN")]);

    app.post("/issues")
        .from("/")
        .form([("tracker", "asana"), ("title", "")])
        .await
        .assert_invalid(&["tracker", "title"]);

    http.assert_nothing_sent();
}
