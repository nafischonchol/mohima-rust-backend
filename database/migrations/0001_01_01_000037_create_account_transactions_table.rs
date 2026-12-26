use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("account_transactions", |table| {
            table.id();
            table.big_integer("account_id");
            table.string("type");
            table.double("amount");
            table.string("reference").nullable();
            table.text("note").nullable();
            table.timestamps();
            table.index(["account_id"]);
        })
        .await
}
