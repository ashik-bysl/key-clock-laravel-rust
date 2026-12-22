use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("databasechangeloglock", |table| {
            table.integer("id").primary();
            table.boolean("locked");
            table.timestamp("lockgranted").nullable();
            table.string("lockedby").nullable();
        })
        .await
}
