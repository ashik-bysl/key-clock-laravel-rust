use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_consent", |table| {
            table.string("id").length(36).primary();
            table.string("client_id").nullable();
            table.string("user_id").length(36);
            table.big_integer("created_date").nullable();
            table.big_integer("last_updated_date").nullable();
            table.string("client_storage_provider").length(36).nullable();
            table.string("external_client_id").nullable();
            table.unique(["client_id", "client_storage_provider", "external_client_id", "user_id"]).name("uk_jkuwuvd56ontgsuhogm8uewrt");
            table.index(["user_id"]).name("idx_user_consent");
            table.foreign(["user_id"]).references("user_entity", ["id"]).name("fk_grntcsnt_user").deferrable();
        })
        .await
}
