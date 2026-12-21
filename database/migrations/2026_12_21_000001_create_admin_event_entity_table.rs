use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("admin_event_entity", |table| {
            table.string("id").length(36).primary();
            table.big_integer("admin_event_time").nullable();
            table.string("realm_id").nullable();
            table.string("operation_type").nullable();
            table.string("auth_realm_id").nullable();
            table.string("auth_client_id").nullable();
            table.string("auth_user_id").nullable();
            table.string("ip_address").nullable();
            table.string("resource_path").length(2550).nullable();
            table.text("representation").nullable();
            table.string("error").nullable();
            table.string("resource_type").length(64).nullable();
            table.index(["realm_id", "admin_event_time"]).name("idx_admin_event_time");
        })
        .await
}
