use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("realm_default_groups", |table| {
            table.string("realm_id").length(36);
            table.string("group_id").length(36);
            table.unique(["group_id"]).name("realm_default_groups_group_id_key");
            table.primary(["realm_id", "group_id"]);
            table.index(["realm_id"]).name("idx_realm_def_grp_realm");
            table.foreign(["realm_id"]).references("realm", ["id"]).name("fk_def_groups_realm").deferrable();
        })
        .await
}
