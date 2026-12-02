use app::jobs::SyncCalendar;
use app::models::Account;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn accounts_are_listed_without_their_feed_urls(app: Application) -> laravel::Result<()> {
    Account::factory()
        .with_feed("https://calendar.example.com/secret.ics")
        .create()
        .await?;

    app.get("/accounts")
        .await
        .assert_inertia()
        .component("Accounts")
        .has_count("accounts", 1)
        .first("accounts", |account| {
            account.equals("connected", true).missing("feed_url").etc()
        });

    Ok(())
}

#[laravel::test]
async fn adding_an_account_with_a_feed_syncs_it(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();

    app.post("/accounts")
        .form([
            ("name", "Work 1"),
            ("email", "me@work.example.com"),
            ("color", "emerald"),
            ("feed_url", "webcal://calendar.example.com/work.ics"),
        ])
        .await
        .assert_redirect_to("/accounts");

    let account = Account::first_where(Account::name.eq("Work 1"))
        .await?
        .expect("account");
    assert_eq!(
        account.feed_url.as_deref().map(String::as_str),
        Some("webcal://calendar.example.com/work.ics")
    );
    queue.assert_pushed_where::<SyncCalendar>(|job| job.account.id == account.id);

    Ok(())
}

#[laravel::test]
async fn accounts_need_a_name_a_known_color_and_a_calendar_url(app: Application) {
    let queue = queue::fake();

    app.post("/accounts")
        .from("/accounts")
        .form([
            ("name", ""),
            ("color", "plaid"),
            ("feed_url", "ftp://nope"),
            ("email", "nope"),
        ])
        .await
        .assert_invalid(&["name", "color", "feed_url", "email"]);

    queue.assert_nothing_pushed();
}

#[laravel::test]
async fn updating_an_account_keeps_its_feed_unless_a_new_one_is_given(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let account = Account::factory()
        .with_feed("https://calendar.example.com/old.ics")
        .create()
        .await?;

    app.patch(format!("/accounts/{}", account.id))
        .json(json!({ "name": "School", "feed_url": null }))
        .await;

    let unchanged = Account::find_or_fail(account.id).await?;
    assert_eq!(unchanged.name, "School");
    assert_eq!(
        unchanged.feed_url.as_deref().map(String::as_str),
        Some("https://calendar.example.com/old.ics")
    );
    queue.assert_nothing_pushed();

    app.patch(format!("/accounts/{}", account.id))
        .json(json!({ "feed_url": "https://calendar.example.com/new.ics" }))
        .await
        .assert_redirect_to("/accounts");

    let updated = Account::find_or_fail(account.id).await?;
    assert_eq!(
        updated.feed_url.as_deref().map(String::as_str),
        Some("https://calendar.example.com/new.ics")
    );
    queue.assert_pushed_times::<SyncCalendar>(1);

    Ok(())
}

#[laravel::test]
async fn accounts_can_be_removed(app: Application) -> laravel::Result<()> {
    let account = create!(Account::factory() { name: "Personal 2" }).await?;

    app.delete(format!("/accounts/{}", account.id))
        .await
        .assert_redirect_to("/accounts");

    app.assert_model_missing(&account).await;

    Ok(())
}
