use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("resource_attribute", |table| {
            table.string("id").length(36).default("sybase-needs-something-here").primary();
            table.string("name");
            table.string("value").nullable();
            table.string("resource_id").length(36);
            table.foreign(["resource_id"]).references("resource_server_resource", ["id"]).name("fk_5hrm2vlf9ql5fu022kqepovbr").deferrable();
        })
        .await
}
