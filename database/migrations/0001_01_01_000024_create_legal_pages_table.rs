use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("legal_pages", |table| {
            table.id();
            table.string("title");
            table.string("slug").unique();
            table.text("content");
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await
}
