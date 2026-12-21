use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("username_login_failure", |table| {
            table.string("realm_id").length(36);
            table.string("username");
            table.integer("failed_login_not_before").nullable();
            table.big_integer("last_failure").nullable();
            table.string("last_ip_failure").nullable();
            table.integer("num_failures").nullable();
            table.primary(["realm_id", "username"]);
        })
        .await
}
