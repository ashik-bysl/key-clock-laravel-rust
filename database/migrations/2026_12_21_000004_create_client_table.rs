use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("client", |table| {
            table.string("id").length(36).primary();
            table.boolean("enabled").default(false);
            table.boolean("full_scope_allowed").default(false);
            table.string("client_id").nullable();
            table.integer("not_before").nullable();
            table.boolean("public_client").default(false);
            table.string("secret").nullable();
            table.string("base_url").nullable();
            table.boolean("bearer_only").default(false);
            table.string("management_url").nullable();
            table.boolean("surrogate_auth_required").default(false);
            table.string("realm_id").length(36).nullable();
            table.string("protocol").nullable();
            table.integer("node_rereg_timeout").default(0).nullable();
            table.boolean("frontchannel_logout").default(false);
            table.boolean("consent_required").default(false);
            table.string("name").nullable();
            table.boolean("service_accounts_enabled").default(false);
            table.string("client_authenticator_type").nullable();
            table.string("root_url").nullable();
            table.string("description").nullable();
            table.string("registration_token").nullable();
            table.boolean("standard_flow_enabled").default(true);
            table.boolean("implicit_flow_enabled").default(false);
            table.boolean("direct_access_grants_enabled").default(false);
            table.boolean("always_display_in_console").default(false);
            table.unique(["realm_id", "client_id"]).name("uk_b71cjlbenv945rb6gcon438at");
            table.index(["client_id"]).name("idx_client_id");
        })
        .await
}
