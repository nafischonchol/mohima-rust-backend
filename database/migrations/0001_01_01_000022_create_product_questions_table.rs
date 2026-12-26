use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("product_questions", |table| {
            table.id();
            table.big_integer("product_id");
            table.big_integer("client_id").nullable();
            table.string("asker_name").nullable();
            table.text("question");
            table.text("answer").nullable();
            table.integer("likes_count").default(0);
            table.boolean("is_published").default(true);
            table.timestamps();
            table.index(["product_id", "is_published"]);
        })
        .await
}
