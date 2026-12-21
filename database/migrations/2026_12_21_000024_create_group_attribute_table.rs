use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("group_attribute", |table| {
            table.string("id").length(36).default("sybase-needs-something-here").primary();
            table.string("name");
            table.string("value").nullable();
            table.string("group_id").length(36);
            table.index(["group_id"]).name("idx_group_attr_group");
            table.foreign(["group_id"]).references("keycloak_group", ["id"]).name("fk_group_attribute_group").deferrable();
        })
        .await?;
    tx.query(r#"CREATE INDEX "idx_group_att_by_name_value" ON "group_attribute" USING BTREE ("name", (((value)::varchar(250))))"#).statement().await?;
    Ok(())
}
