use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("migration_model", |table| {
            table.string("id").length(36).primary();
            table.string("version").length(36).nullable();
            table.big_integer("update_time").default(0);
            table.index(["update_time"]).name("idx_update_time");
        })
        .await
}
