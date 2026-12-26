use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("chat_messages", |table| {
            table.id();
            table.big_integer("conversation_id");
            table.string("sender_type").default("customer");
            table.text("message");
            table.timestamps();
            table.index(["conversation_id"]);
        })
        .await
}
