use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("units", |table| {
            table.id();
            table.string("name");
            table.string("short_name");
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await
}
