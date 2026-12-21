use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("composite_role", |table| {
            table.string("composite").length(36);
            table.string("child_role").length(36);
            table.primary(["composite", "child_role"]);
            table.index(["composite"]).name("idx_composite");
            table.index(["child_role"]).name("idx_composite_child");
            table.foreign(["composite"]).references("keycloak_role", ["id"]).name("fk_a63wvekftu8jo1pnj81e7mce2").deferrable();
            table.foreign(["child_role"]).references("keycloak_role", ["id"]).name("fk_gr7thllb9lu8q4vqa4524jjy8").deferrable();
        })
        .await
}
