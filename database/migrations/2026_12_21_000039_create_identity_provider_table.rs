use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("identity_provider", |table| {
            table.string("internal_id").length(36).primary();
            table.boolean("enabled").default(false);
            table.string("provider_alias").nullable();
            table.string("provider_id").nullable();
            table.boolean("store_token").default(false);
            table.boolean("authenticate_by_default").default(false);
            table.string("realm_id").length(36).nullable();
            table.boolean("add_token_role").default(true);
            table.boolean("trust_email").default(false);
            table.string("first_broker_login_flow_id").length(36).nullable();
            table.string("post_broker_login_flow_id").length(36).nullable();
            table.string("provider_display_name").nullable();
            table.boolean("link_only").default(false);
            table.unique(["provider_alias", "realm_id"]).name("uk_2daelwnibji49avxsrtuf6xj33");
            table.index(["realm_id"]).name("idx_ident_prov_realm");
            table.foreign(["realm_id"]).references("realm", ["id"]).name("fk2b4ebc52ae5c3b34").deferrable();
        })
        .await
}
