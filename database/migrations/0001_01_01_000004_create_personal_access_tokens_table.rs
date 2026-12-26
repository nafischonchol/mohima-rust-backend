use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("personal_access_tokens", |table| {
            table.id();
            table.string("tokenable_type");
            table.big_integer("tokenable_id");
            table.string("name");
            table.string("token").unique();
            table.text("abilities").nullable();
            table.timestamp("last_used_at").nullable();
            table.timestamp("expires_at").nullable();
            table.timestamps();
            table.index(["tokenable_type", "tokenable_id"]);
        })
        .await
}
