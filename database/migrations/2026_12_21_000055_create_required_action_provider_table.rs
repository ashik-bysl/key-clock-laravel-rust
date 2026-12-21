use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("required_action_provider", |table| {
            table.string("id").length(36).primary();
            table.string("alias").nullable();
            table.string("name").nullable();
            table.string("realm_id").length(36).nullable();
            table.boolean("enabled").default(false);
            table.boolean("default_action").default(false);
            table.string("provider_id").nullable();
            table.integer("priority").nullable();
            table.index(["realm_id"]).name("idx_req_act_prov_realm");
            table.foreign(["realm_id"]).references("realm", ["id"]).name("fk_req_act_realm").deferrable();
        })
        .await
}
