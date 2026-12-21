use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("idp_mapper_config", |table| {
            table.string("idp_mapper_id").length(36);
            table.text("value").nullable();
            table.string("name");
            table.primary(["idp_mapper_id", "name"]);
            table.foreign(["idp_mapper_id"]).references("identity_provider_mapper", ["id"]).name("fk_idpmconfig").deferrable();
        })
        .await
}
