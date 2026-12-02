use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("accounts", |table| {
            table.id();
            table.string("name");
            table.string("email").nullable();
            table.string("color");
            table.text("feed_url").nullable();
            table.timestamp("synced_at").nullable();
            table.text("sync_error").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("calendar_events", |table| {
            table.id();
            table.foreign_id("account_id").constrained().cascade_on_delete();
            table.string("uid");
            table.string("title");
            table.string("location").nullable();
            table.timestamp("starts_at");
            table.timestamp("ends_at");
            table.boolean("all_day").default(false);
            table.timestamps();

            table.index(["starts_at", "ends_at"]);
        })
        .await
}
