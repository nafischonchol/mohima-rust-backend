use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("search_logs", |table| {
            table.id();
            table.string("keyword");
            table.integer("hits").default(1);
            table.integer("clicks").default(0);
            table.timestamps();
            table.index(["keyword"]);
        })
        .await
}
