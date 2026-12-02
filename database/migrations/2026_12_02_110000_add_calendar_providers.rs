use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("accounts", |table| {
            table.string("provider").default("ics");
            table.text("oauth_token").nullable();
        })
        .await?;

    tx.schema()
        .alter("calendar_events", |table| {
            table.text("description").nullable();
            table.text("url").nullable();
        })
        .await
}
