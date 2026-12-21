use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_entity", |table| {
            table.string("id").length(36).primary();
            table.string("email").nullable();
            table.string("email_constraint").nullable();
            table.boolean("email_verified").default(false);
            table.boolean("enabled").default(false);
            table.string("federation_link").nullable();
            table.string("first_name").nullable();
            table.string("last_name").nullable();
            table.string("realm_id").nullable();
            table.string("username").nullable();
            table.big_integer("created_timestamp").nullable();
            table.string("service_account_client_link").nullable();
            table.integer("not_before").default(0);
            table.unique(["realm_id", "email_constraint"]).name("uk_dykn684sl8up1crfei6eckhd7");
            table.unique(["realm_id", "username"]).name("uk_ru8tt6t700s9v50bu18ws5ha6");
            table.index(["email"]).name("idx_user_email");
            table.index(["realm_id", "service_account_client_link"]).name("idx_user_service_account");
        })
        .await
}
