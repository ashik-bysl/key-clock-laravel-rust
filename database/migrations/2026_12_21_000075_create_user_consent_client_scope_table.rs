use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_consent_client_scope", |table| {
            table.string("user_consent_id").length(36);
            table.string("scope_id").length(36);
            table.primary(["user_consent_id", "scope_id"]);
            table.index(["user_consent_id"]).name("idx_usconsent_clscope");
            table.foreign(["user_consent_id"]).references("user_consent", ["id"]).name("fk_grntcsnt_clsc_usc").deferrable();
        })
        .await
}
