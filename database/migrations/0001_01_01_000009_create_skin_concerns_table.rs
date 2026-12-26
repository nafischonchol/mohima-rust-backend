use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("skin_concerns", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.string("icon").nullable();
            table.string("accent").nullable();
            table.string("image").nullable();
            table.text("description").nullable();
            table.json("benefits").nullable();
            table.json("ingredients").nullable();
            table.string("meta_title").nullable();
            table.string("meta_description").nullable();
            table.boolean("is_active").default(true);
            table.integer("sort_order").default(0);
            table.timestamps();
            table.index(["is_active", "sort_order"]);
        })
        .await
}
