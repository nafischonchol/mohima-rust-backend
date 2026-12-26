use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("order_items", |table| {
            table.id();
            table.big_integer("order_id");
            table.big_integer("product_id").nullable();
            table.big_integer("product_variant_id").nullable();
            table.json("product_snapshot").nullable();
            table.double("unit_price").default(0.0);
            table.integer("quantity").default(1);
            table.double("total").default(0.0);
            table.timestamps();
            table.index(["order_id"]);
        })
        .await
}
