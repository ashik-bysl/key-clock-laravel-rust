use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("event_entity", |table| {
            table.string("id").length(36).primary();
            table.string("client_id").nullable();
            table.string("details_json").length(2550).nullable();
            table.string("error").nullable();
            table.string("ip_address").nullable();
            table.string("realm_id").nullable();
            table.string("session_id").nullable();
            table.big_integer("event_time").nullable();
            table.string("type").nullable();
            table.string("user_id").nullable();
            table.text("details_json_long_value").nullable();
            table.index(["realm_id", "event_time"]).name("idx_event_time");
        })
        .await
}
