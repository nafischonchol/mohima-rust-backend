use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("payments", |table| {
            table.id();
            table.string("party_type");
            table.big_integer("party_id").nullable();
            table.big_integer("account_id").nullable();
            table.double("amount");
            table.string("method").default("cash");
            table.text("note").nullable();
            table.timestamps();
            table.index(["party_type", "party_id"]);
        })
        .await
}
