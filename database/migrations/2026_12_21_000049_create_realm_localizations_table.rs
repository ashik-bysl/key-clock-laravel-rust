use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("realm_localizations", |table| {
            table.string("realm_id");
            table.string("locale");
            table.text("texts");
            table.primary(["realm_id", "locale"]);
        })
        .await
}
