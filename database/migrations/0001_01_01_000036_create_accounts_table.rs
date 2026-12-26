use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("accounts", |table| {
            table.id();
            table.string("name");
            table.string("account_number").nullable();
            table.string("type").default("cash");
            table.double("balance").default(0.0);
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await
}
