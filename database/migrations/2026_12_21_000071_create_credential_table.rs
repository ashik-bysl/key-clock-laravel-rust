use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("credential", |table| {
            table.string("id").length(36).primary();
            table.binary("salt").nullable();
            table.string("type").nullable();
            table.string("user_id").length(36).nullable();
            table.big_integer("created_date").nullable();
            table.string("user_label").nullable();
            table.text("secret_data").nullable();
            table.text("credential_data").nullable();
            table.integer("priority").nullable();
            table.index(["user_id"]).name("idx_user_credential");
            table.foreign(["user_id"]).references("user_entity", ["id"]).name("fk_pfyr0glasqyl0dei3kl69r6v0").deferrable();
        })
        .await
}
