use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("product_reviews", |table| {
            table.id();
            table.big_integer("product_id");
            table.big_integer("client_id").nullable();
            table.string("reviewer_name").nullable();
            table.integer("rating").default(5);
            table.text("comment").nullable();
            table.integer("helpful_count").default(0);
            table.string("status").default("approved");
            table.timestamps();
            table.index(["product_id", "status"]);
        })
        .await
}
