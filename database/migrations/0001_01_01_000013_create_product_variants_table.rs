use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("product_variants", |table| {
            table.id();
            table.big_integer("product_id");
            table.string("sku");
            table.string("barcode").nullable();
            table.double("price").default(0.0);
            table.double("purchase_price").nullable();
            table.double("discount_price").nullable();
            table.integer("stock").default(0);
            table.boolean("is_active").default(true);
            table.timestamps();
            table.index(["product_id", "is_active"]);
        })
        .await
}
