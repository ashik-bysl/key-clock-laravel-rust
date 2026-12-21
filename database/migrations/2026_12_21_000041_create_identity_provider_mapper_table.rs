use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("identity_provider_mapper", |table| {
            table.string("id").length(36).primary();
            table.string("name");
            table.string("idp_alias");
            table.string("idp_mapper_name");
            table.string("realm_id").length(36);
            table.index(["realm_id"]).name("idx_id_prov_mapp_realm");
            table.foreign(["realm_id"]).references("realm", ["id"]).name("fk_idpm_realm").deferrable();
        })
        .await
}
