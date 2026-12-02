use app::models::Task;
use laravel::testing::prelude::*;

#[laravel::test]
async fn tasks_can_be_added_for_a_day(app: Application) {
    app.post("/tasks")
        .from("/")
        .form([("title", "Buy milk"), ("due_on", "2027-01-15")])
        .await
        .assert_redirect_to("/");

    app.assert_database_has("tasks", json!({ "title": "Buy milk", "due_on": "2027-01-15" }))
        .await;
}

#[laravel::test]
async fn tasks_need_a_title_and_a_day(app: Application) {
    app.post("/tasks")
        .from("/")
        .form([("title", ""), ("due_on", "soon")])
        .await
        .assert_invalid(&["title", "due_on"]);

    app.assert_database_count("tasks", 0).await;
}

#[laravel::test]
async fn tasks_can_be_completed_and_reopened(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.patch(format!("/tasks/{}", task.id))
        .from("/")
        .json(json!({ "completed": true }))
        .await
        .assert_redirect();

    let completed = Task::find_or_fail(task.id).await?;
    assert!(completed.completed_at.is_some());
    assert_eq!(completed.title, task.title);

    app.patch(format!("/tasks/{}", task.id))
        .from("/")
        .json(json!({ "completed": false }))
        .await
        .assert_redirect();

    assert!(Task::find_or_fail(task.id).await?.completed_at.is_none());

    Ok(())
}

#[laravel::test]
async fn tasks_can_be_renamed_and_moved(app: Application) -> laravel::Result<()> {
    let task = Task::factory().completed().create().await?;

    app.patch(format!("/tasks/{}", task.id))
        .from("/")
        .json(json!({ "title": "Call mom", "due_on": "2027-02-01" }))
        .await
        .assert_redirect();

    let task = Task::find_or_fail(task.id).await?;
    assert_eq!(task.title, "Call mom");
    assert_eq!(task.due_on.to_string(), "2027-02-01");
    assert!(task.completed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn tasks_can_be_deleted(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.delete(format!("/tasks/{}", task.id))
        .from("/")
        .await
        .assert_redirect();

    app.assert_model_missing(&task).await;

    Ok(())
}
