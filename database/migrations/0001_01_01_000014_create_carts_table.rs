use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("carts", |table| {
            table.id();
            table.string("visitor_id");
            table.big_integer("client_id").nullable();
            table.big_integer("product_id");
            table.big_integer("product_variant_id");
            table.integer("quantity").default(1);
            table.timestamps();
            table.index(["visitor_id"]);
            table.index(["client_id"]);
        })
        .await
}
