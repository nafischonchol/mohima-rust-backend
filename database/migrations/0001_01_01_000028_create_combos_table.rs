use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("combos", |table| {
            table.id();
            table.string("title");
            table.string("slug").unique();
            table.text("description").nullable();
            table.double("price").default(0.0);
            table.double("compare_at_price").nullable();
            table.string("image").nullable();
            table.boolean("is_featured").default(false);
            table.boolean("is_active").default(true);
            table.timestamps();
            table.index(["is_active", "is_featured"]);
        })
        .await
}
