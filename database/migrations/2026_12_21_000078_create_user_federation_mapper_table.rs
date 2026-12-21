use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_federation_mapper", |table| {
            table.string("id").length(36).primary();
            table.string("name");
            table.string("federation_provider_id").length(36);
            table.string("federation_mapper_type");
            table.string("realm_id").length(36);
            table.index(["federation_provider_id"]).name("idx_usr_fed_map_fed_prv");
            table.index(["realm_id"]).name("idx_usr_fed_map_realm");
            table.foreign(["federation_provider_id"]).references("user_federation_provider", ["id"]).name("fk_fedmapperpm_fedprv").deferrable();
            table.foreign(["realm_id"]).references("realm", ["id"]).name("fk_fedmapperpm_realm").deferrable();
        })
        .await
}
