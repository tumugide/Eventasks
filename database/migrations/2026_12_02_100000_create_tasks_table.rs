use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tasks", |table| {
            table.id();
            table.string("title");
            table.date("due_on").index();
            table.timestamp("completed_at").nullable();
            table.timestamps();
        })
        .await
}
