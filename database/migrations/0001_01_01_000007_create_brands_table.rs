use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("brands", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.string("icon").nullable();
            table.string("authenticity_video_url").nullable();
            table.boolean("is_active").default(true);
            table.string("meta_title").nullable();
            table.json("meta_keyword").nullable();
            table.text("meta_description").nullable();
            table.string("meta_image").nullable();
            table.text("seo_bottom_content").nullable();
            table.text("seo_bottom_content_bn").nullable();
            table.json("faqs").nullable();
            table.json("faqs_bn").nullable();
            table.timestamps();
            table.index(["is_active", "name"]);
        })
        .await
}
