use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("blog_posts", |table| {
            table.id();
            table.big_integer("blog_category_id").nullable();
            table.string("title");
            table.string("slug").unique();
            table.text("excerpt").nullable();
            table.text("content").nullable();
            table.string("featured_image").nullable();
            table.boolean("is_featured").default(false);
            table.string("status").default("published");
            table.timestamps();
            table.index(["status", "is_featured"]);
        })
        .await
}
