use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("databasechangelog", |table| {
            table.string("id");
            table.string("author");
            table.string("filename");
            table.date_time("dateexecuted");
            table.integer("orderexecuted");
            table.string("exectype").length(10);
            table.string("md5sum").length(35).nullable();
            table.string("description").nullable();
            table.string("comments").nullable();
            table.string("tag").nullable();
            table.string("liquibase").length(20).nullable();
            table.string("contexts").nullable();
            table.string("labels").nullable();
            table.string("deployment_id").length(10).nullable();
        })
        .await
}
