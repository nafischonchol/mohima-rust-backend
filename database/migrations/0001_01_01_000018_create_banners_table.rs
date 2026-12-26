use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("banners", |table| {
            table.id();
            table.string("type");
            table.string("title").nullable();
            table.string("subtitle").nullable();
            table.string("image").nullable();
            table.string("mobile_image").nullable();
            table.string("link").nullable();
            table.string("button_text").nullable();
            table.boolean("is_active").default(true);
            table.integer("sort_order").default(0);
            table.timestamps();
            table.index(["type", "is_active"]);
        })
        .await
}
