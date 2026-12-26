use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("adjustments", |table| {
            table.id();
            table.big_integer("product_variant_id");
            table.string("type");
            table.integer("quantity");
            table.text("reason").nullable();
            table.timestamps();
            table.index(["product_variant_id"]);
        })
        .await
}
