use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("client_addresses", |table| {
            table.id();
            table.big_integer("client_id");
            table.string("name");
            table.string("phone");
            table.text("address");
            table.string("city");
            table.string("label").default("HOME");
            table.boolean("is_default").default(false);
            table.timestamps();
            table.index(["client_id"]);
        })
        .await
}
