use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("districts", |table| {
            table.id();
            table.integer("division_id");
            table.string("name");
            table.string("bn_name");
            table.string("lat").nullable();
            table.string("lon").nullable();
            table.index(["name"]);
        })
        .await
}
