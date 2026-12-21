use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("keycloak_group", |table| {
            table.string("id").length(36).primary();
            table.string("name").nullable();
            table.string("parent_group").length(36);
            table.string("realm_id").length(36).nullable();
            table.unique(["realm_id", "parent_group", "name"]).name("sibling_names");
        })
        .await
}
