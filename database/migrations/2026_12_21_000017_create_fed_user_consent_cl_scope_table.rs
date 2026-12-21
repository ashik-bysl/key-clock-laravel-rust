use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("fed_user_consent_cl_scope", |table| {
            table.string("user_consent_id").length(36);
            table.string("scope_id").length(36);
            table.primary(["user_consent_id", "scope_id"]);
        })
        .await
}
