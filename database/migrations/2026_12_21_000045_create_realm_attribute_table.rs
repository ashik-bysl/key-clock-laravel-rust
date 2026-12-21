use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("realm_attribute", |table| {
            table.string("name");
            table.string("realm_id").length(36);
            table.text("value").nullable();
            table.primary(["name", "realm_id"]);
            table.index(["realm_id"]).name("idx_realm_attr_realm");
            table.foreign(["realm_id"]).references("realm", ["id"]).name("fk_8shxd6l3e9atqukacxgpffptw").deferrable();
        })
        .await
}
