use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("realm_required_credential", |table| {
            table.string("type");
            table.string("form_label").nullable();
            table.boolean("input").default(false);
            table.boolean("secret").default(false);
            table.string("realm_id").length(36);
            table.primary(["realm_id", "type"]);
            table.foreign(["realm_id"]).references("realm", ["id"]).name("fk_5hg65lybevavkqfki3kponh9v").deferrable();
        })
        .await
}
