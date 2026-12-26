use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("purchases", |table| {
            table.id();
            table.string("reference_no").unique();
            table.string("supplier_name").nullable();
            table.double("total_amount").default(0.0);
            table.double("paid_amount").default(0.0);
            table.string("status").default("received");
            table.json("items").nullable();
            table.timestamps();
        })
        .await
}
