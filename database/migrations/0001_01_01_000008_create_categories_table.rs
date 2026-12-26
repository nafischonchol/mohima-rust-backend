use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.string("icon").nullable();
            table.big_integer("parent_id").nullable();
            table.boolean("is_active").default(true);
            table.boolean("is_header_menu").default(false);
            table.string("meta_title").nullable();
            table.json("meta_keyword").nullable();
            table.text("meta_description").nullable();
            table.string("meta_image").nullable();
            table.text("seo_bottom_content").nullable();
            table.text("seo_bottom_content_bn").nullable();
            table.json("faqs").nullable();
            table.json("faqs_bn").nullable();
            table.string("landing_headline").nullable();
            table.text("landing_subtitle").nullable();
            table.string("landing_video_url").nullable();
            table.string("landing_badge").nullable();
            table.json("landing_benefits").nullable();
            table.json("landing_steps").nullable();
            table.timestamps();
            table.index(["parent_id"]);
            table.index(["is_active", "is_header_menu"]);
        })
        .await
}
