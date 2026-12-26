use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("coupons", |table| {
            table.id();
            table.string("code").unique();
            table.string("title").nullable();
            table.string("type").default("fixed");
            table.double("value").default(0.0);
            table.double("min_order_amount").default(0.0);
            table.double("max_discount_amount").nullable();
            table.boolean("is_active").default(true);
            table.boolean("show_in_storefront_banner").default(false);
            table.string("banner_text").nullable();
            table.string("banner_image").nullable();
            table.timestamp("starts_at").nullable();
            table.timestamp("expires_at").nullable();
            table.timestamps();
            table.index(["is_active", "show_in_storefront_banner"]);
        })
        .await
}
