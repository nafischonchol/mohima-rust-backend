use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("skin_types", |table| {
            table.id();
            table.string("name").unique();
            table.string("slug").unique();
            table.json("characteristics").nullable();
            table.json("recommended_ingredients").nullable();
            table.boolean("is_active").default(true);
            table.integer("sort_order").default(0);
            table.timestamps();
            table.index(["is_active", "sort_order"]);
        })
        .await
}
