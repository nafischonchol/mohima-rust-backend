use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("faqs", |table| {
            table.id();
            table.string("question");
            table.text("answer");
            table.string("category").nullable();
            table.integer("sort_order").default(0);
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await
}
