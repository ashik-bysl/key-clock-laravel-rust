use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("group_role_mapping", |table| {
            table.string("role_id").length(36);
            table.string("group_id").length(36);
            table.primary(["role_id", "group_id"]);
            table.index(["group_id"]).name("idx_group_role_mapp_group");
            table.foreign(["group_id"]).references("keycloak_group", ["id"]).name("fk_group_role_group").deferrable();
        })
        .await
}
