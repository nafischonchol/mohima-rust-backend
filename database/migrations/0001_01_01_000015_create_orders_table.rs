use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table.string("invoice_no").unique();
            table.big_integer("client_id").nullable();
            table.json("client_snapshot").nullable();
            table.double("total_amount").default(0.0);
            table.double("discount_amount").default(0.0);
            table.double("grand_total").default(0.0);
            table.double("tax_amount").default(0.0);
            table.double("delivery_charge").nullable();
            table.double("paid_amount").default(0.0);
            table.double("change_amount").default(0.0);
            table.string("status").default("placed");
            table.string("parcel_booking_status").nullable();
            table.string("latest_courier_provider").nullable();
            table.timestamps();
            table.index(["client_id"]);
            table.index(["status"]);
        })
        .await
}
