use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.string("name");
            table.string("bangla_name").nullable();
            table.string("slug");
            table.text("description").nullable();
            table.text("short_description").nullable();
            table.big_integer("category_id");
            table.big_integer("brand_id").nullable();
            table.json("youtube_video_urls").nullable();
            table.double("weight").nullable();
            table.string("meta_title").nullable();
            table.text("meta_description").nullable();
            table.json("meta_keywords").nullable();
            table.string("meta_image").nullable();
            table.string("image").nullable();
            table.string("blur_image").nullable();
            table.string("status").default("active");
            table.timestamps();
            table.index(["status", "category_id"]);
            table.index(["status", "brand_id"]);
            table.index(["slug"]);
        })
        .await
}
