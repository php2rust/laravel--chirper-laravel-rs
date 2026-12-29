use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("chirps", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("message").length(255);
            table.timestamps();
        })
        .await
}
