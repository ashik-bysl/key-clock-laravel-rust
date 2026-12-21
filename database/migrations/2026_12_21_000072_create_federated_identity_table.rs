use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("federated_identity", |table| {
            table.string("identity_provider");
            table.string("realm_id").length(36).nullable();
            table.string("federated_user_id").nullable();
            table.string("federated_username").nullable();
            table.text("token").nullable();
            table.string("user_id").length(36);
            table.primary(["identity_provider", "user_id"]);
            table.index(["federated_user_id"]).name("idx_fedidentity_feduser");
            table.index(["user_id"]).name("idx_fedidentity_user");
            table.foreign(["user_id"]).references("user_entity", ["id"]).name("fk404288b92ef007a6").deferrable();
        })
        .await
}
