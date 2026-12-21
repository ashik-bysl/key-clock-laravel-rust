use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_attribute", |table| {
            table.string("name");
            table.string("value").nullable();
            table.string("user_id").length(36);
            table.string("id").length(36).default("sybase-needs-something-here").primary();
            table.index(["user_id"]).name("idx_user_attribute");
            table.index(["name", "value"]).name("idx_user_attribute_name");
            table.foreign(["user_id"]).references("user_entity", ["id"]).name("fk_5hrm2vlf9ql5fu043kqepovbr").deferrable();
        })
        .await
}
