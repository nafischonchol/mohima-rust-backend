use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("wishlists", |table| {
            table.id();
            table.big_integer("client_id").nullable();
            table.string("guest_token").nullable();
            table.big_integer("product_id");
            table.timestamps();
            table.index(["client_id"]);
            table.index(["guest_token"]);
            table.index(["product_id"]);
        })
        .await
}
