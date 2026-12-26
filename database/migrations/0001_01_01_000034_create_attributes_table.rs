use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("attributes", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.json("values").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await
}
