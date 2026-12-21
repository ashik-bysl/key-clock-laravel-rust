use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_role_mapping", |table| {
            table.string("role_id");
            table.string("user_id").length(36);
            table.primary(["role_id", "user_id"]);
            table.index(["user_id"]).name("idx_user_role_mapping");
            table.foreign(["user_id"]).references("user_entity", ["id"]).name("fk_c4fqv34p1mbylloxang7b1q3l").deferrable();
        })
        .await
}
