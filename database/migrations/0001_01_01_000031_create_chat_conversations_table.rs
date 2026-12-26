use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("chat_conversations", |table| {
            table.id();
            table.big_integer("client_id").nullable();
            table.string("visitor_id").nullable();
            table.string("channel").default("web");
            table.string("status").default("open");
            table.timestamps();
            table.index(["client_id"]);
        })
        .await
}
