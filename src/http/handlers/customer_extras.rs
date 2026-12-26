use laravel::db::col;
use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::auth::authenticated_actor_id;
use crate::http::handlers::customer_cart::resolve_cart_owner;
use crate::http::handlers::customer_content::find_published_blog;
use crate::http::handlers::customer_product::load_active_products_page;
use crate::http::responses::{
    extract_id_from_slug, ok, ok_message, response_error, response_not_found, response_success,
    storage_url,
};
use crate::models::{
    BlogComment, Brand, Category, ChatConversation, ChatMessage, LegalPage, Product,
    ProductVariant, SearchLog, SkinConcern, SkinType,
};

#[laravel::input]
#[derive(Debug)]
pub struct SearchClickRequest {
    pub keyword: String,
}

#[laravel::input]
#[derive(Debug)]
pub struct BlogCommentRequest {
    pub comment: String,
    pub author_name: Option<String>,
}

#[laravel::input]
#[derive(Debug)]
pub struct ChatSendRequest {
    pub message: String,
}

#[laravel::query]
#[derive(Debug, Default)]
pub struct CatalogResolveQuery {
    pub slug1: Option<String>,
    pub slug2: Option<String>,
    pub page: Option<u64>,
    pub per_page: Option<u64>,
}

/// `GET /customer/catalog/resolve` — matches PHP `ProductService::resolveCatalogPage`.
pub async fn resolve_catalog_page(request: Request) -> (StatusCode, Json<Value>) {
    let qp: CatalogResolveQuery = request.query().await.unwrap_or_default();
    let slug1 = qp.slug1.as_deref().map(str::trim).unwrap_or("");
    let slug2 = qp.slug2.as_deref().map(str::trim).unwrap_or("");

    if slug1.is_empty() {
        return response_error("Page not found", StatusCode::NOT_FOUND, None);
    }

    let page = qp.page.unwrap_or(1);
    let per_page = qp.per_page.unwrap_or(20);

    // 1. Check Category
    if let Ok(Some(cat)) = Category::query()
        .filter(col("slug").eq(slug1))
        .filter(col("is_active").eq(true))
        .first()
        .await
    {
        if !slug2.is_empty() {
            let Ok(Some(brand)) = Brand::query()
                .filter(col("slug").eq(slug2))
                .filter(col("is_active").eq(true))
                .first()
                .await
            else {
                return response_error("Page not found", StatusCode::NOT_FOUND, None);
            };

            let (products, pagination) = load_active_products_page(
                per_page,
                page,
                Some(cat.id),
                Some(brand.id),
                None,
            )
            .await
            .unwrap_or_default();

            return ok(json!({
                "type": "category_brand",
                "entity": {
                    "id": cat.id,
                    "name": format!("{} - {}", cat.name, brand.name),
                    "slug": format!("{}/{}", cat.slug, brand.slug),
                },
                "category": { "id": cat.id, "name": cat.name, "slug": cat.slug },
                "brand": { "id": brand.id, "name": brand.name, "slug": brand.slug },
                "seo": { "meta_title": cat.meta_title, "meta_description": cat.meta_description },
                "extra": null,
                "breadcrumbs": [
                    { "name": "Home", "slug": "" },
                    { "name": cat.name, "slug": cat.slug },
                    { "name": brand.name, "slug": format!("{}/{}", cat.slug, brand.slug) },
                ],
                "products": products,
                "pagination": pagination,
            }));
        }

        let (products, pagination) =
            load_active_products_page(per_page, page, Some(cat.id), None, None)
                .await
                .unwrap_or_default();

        return ok(json!({
            "type": "category",
            "entity": { "id": cat.id, "name": cat.name, "slug": cat.slug },
            "seo": { "meta_title": cat.meta_title, "meta_description": cat.meta_description },
            "extra": null,
            "breadcrumbs": [
                { "name": "Home", "slug": "" },
                { "name": cat.name, "slug": cat.slug },
            ],
            "products": products,
            "pagination": pagination,
        }));
    }

    // 2. Check Brand
    if let Ok(Some(brand)) = Brand::query()
        .filter(col("slug").eq(slug1))
        .filter(col("is_active").eq(true))
        .first()
        .await
    {
        let (products, pagination) =
            load_active_products_page(per_page, page, None, Some(brand.id), None)
                .await
                .unwrap_or_default();

        return ok(json!({
            "type": "brand",
            "entity": { "id": brand.id, "name": brand.name, "slug": brand.slug },
            "seo": { "meta_title": brand.meta_title, "meta_description": brand.meta_description },
            "extra": null,
            "breadcrumbs": [
                { "name": "Home", "slug": "" },
                { "name": brand.name, "slug": brand.slug },
            ],
            "products": products,
            "pagination": pagination,
        }));
    }

    // 3. Check Skin Concern
    if let Ok(Some(concern)) = SkinConcern::query()
        .filter(col("slug").eq(slug1))
        .filter(col("is_active").eq(true))
        .first()
        .await
    {
        let (products, pagination) = load_active_products_page(per_page, page, None, None, None)
            .await
            .unwrap_or_default();

        return ok(json!({
            "type": "skin_concern",
            "entity": { "id": concern.id, "name": concern.name, "slug": concern.slug },
            "seo": { "meta_title": concern.meta_title, "meta_description": concern.meta_description },
            "extra": {
                "description": concern.description,
                "benefits": concern.benefits.unwrap_or_else(|| json!([])),
                "ingredients": concern.ingredients.unwrap_or_else(|| json!([])),
            },
            "breadcrumbs": [
                { "name": "Home", "slug": "" },
                { "name": concern.name, "slug": concern.slug },
            ],
            "products": products,
            "pagination": pagination,
        }));
    }

    // 4. Check Skin Type
    if let Ok(Some(st)) = SkinType::query()
        .filter(col("slug").eq(slug1))
        .filter(col("is_active").eq(true))
        .first()
        .await
    {
        let (products, pagination) = load_active_products_page(per_page, page, None, None, None)
            .await
            .unwrap_or_default();

        return ok(json!({
            "type": "skin_type",
            "entity": { "id": st.id, "name": st.name, "slug": st.slug },
            "seo": null,
            "extra": {
                "characteristics": st.characteristics.unwrap_or_else(|| json!([])),
                "recommended_ingredients": st.recommended_ingredients.unwrap_or_else(|| json!([])),
            },
            "breadcrumbs": [
                { "name": "Home", "slug": "" },
                { "name": st.name, "slug": st.slug },
            ],
            "products": products,
            "pagination": pagination,
        }));
    }

    // 5. Check Legal Page
    if let Ok(Some(lp)) = LegalPage::query()
        .filter(col("slug").eq(slug1))
        .filter(col("is_active").eq(true))
        .first()
        .await
    {
        return ok(json!({
            "type": "legal_page",
            "entity": { "id": lp.id, "name": lp.title, "slug": lp.slug },
            "legal_page": lp,
            "seo": null,
            "extra": null,
            "breadcrumbs": [
                { "name": "Home", "slug": "" },
                { "name": lp.title, "slug": lp.slug },
            ],
            "products": [],
            "pagination": null,
        }));
    }

    response_error("Page not found", StatusCode::NOT_FOUND, None)
}

// ---------- Category Landing & Product Related / Cross-links ----------

/// `GET /customer/category-landing/{slug}`
pub async fn category_landing(Params(slug): Params<String>) -> (StatusCode, Json<Value>) {
    let Some(category) = Category::query()
        .filter(col("slug").eq(slug.as_str()))
        .filter(col("is_active").eq(true))
        .first()
        .await
        .ok()
        .flatten()
    else {
        return response_not_found();
    };

    let (products, pagination) = load_active_products_page(12, 1, Some(category.id), None, None)
        .await
        .unwrap_or_else(|_| {
            (
                Vec::new(),
                crate::http::responses::PaginationMeta {
                    current_page: 1,
                    last_page: 1,
                    per_page: 12,
                    total: 0,
                },
            )
        });

    ok(json!({
        "category": category,
        "products": products,
        "pagination": pagination,
    }))
}

/// `GET /customer/product/{slug_url}/related`
pub async fn related_products(Params(slug_url): Params<String>) -> (StatusCode, Json<Value>) {
    let Some(id) = extract_id_from_slug(&slug_url) else {
        return response_not_found();
    };
    let Some(product) = Product::find(id).await.ok().flatten() else {
        return response_not_found();
    };

    let (items, _) = load_active_products_page(8, 1, Some(product.category_id), None, None)
        .await
        .unwrap_or_default();

    let filtered: Vec<Value> = items
        .into_iter()
        .filter(|v| v.get("id").and_then(Value::as_u64) != Some(product.id))
        .take(6)
        .collect();

    ok(filtered)
}

/// `GET /customer/product/{slug_url}/cross-links`
pub async fn cross_links(Params(slug_url): Params<String>) -> (StatusCode, Json<Value>) {
    let Some(id) = extract_id_from_slug(&slug_url) else {
        return response_not_found();
    };
    let Some(product) = Product::find(id).await.ok().flatten() else {
        return response_not_found();
    };

    let category = Category::find(product.category_id).await.ok().flatten();
    ok(json!({
        "category": category,
        "related_categories": [],
        "related_concerns": [],
    }))
}

/// `GET /customer/product/{slug_url}/review-eligibility`
pub async fn review_eligibility(
    Params(slug_url): Params<String>,
    request: Request,
) -> (StatusCode, Json<Value>) {
    if extract_id_from_slug(&slug_url).is_none() {
        return response_not_found();
    }
    let owner = resolve_cart_owner(request.headers()).await;
    ok(json!({
        "eligible": owner.client_id.is_some(),
        "already_reviewed": false,
    }))
}

// ---------- Search Trending & Clicks ----------

/// `GET /customer/search/trending`
pub async fn trending_keywords() -> (StatusCode, Json<Value>) {
    let mut rows = SearchLog::query().order_by("hits").get().await.unwrap_or_default();
    rows.reverse();
    rows.truncate(10);
    let keywords: Vec<String> = rows.into_iter().map(|r| r.keyword).collect();
    ok(keywords)
}

/// `POST /customer/search-logs/click`
pub async fn track_search_click(request: Request) -> (StatusCode, Json<Value>) {
    let payload: SearchClickRequest = match request.json() {
        Ok(p) => p,
        Err(_) => return ok_message("Logged."),
    };

    let kw = payload.keyword.trim().to_owned();
    if kw.is_empty() {
        return ok_message("Logged.");
    }

    if let Ok(Some(mut existing)) = SearchLog::query()
        .filter(col("keyword").eq(kw.as_str()))
        .first()
        .await
    {
        let next_clicks = existing.clicks + 1;
        let _ = SearchLog::update(&mut existing).clicks(next_clicks).await;
    } else {
        let _ = SearchLog::create()
            .keyword(kw)
            .hits(1)
            .clicks(1)
            .await;
    }

    ok_message("Search click recorded.")
}

// ---------- Blog Comments ----------

/// `GET /customer/blogs/{slug}/comments`
pub async fn blog_comments_index(Params(slug): Params<String>) -> (StatusCode, Json<Value>) {
    let Some(post) = find_published_blog(&slug).await else {
        return response_not_found();
    };

    let rows = BlogComment::query()
        .filter(col("blog_post_id").eq(post.id))
        .filter(col("is_approved").eq(true))
        .order_by("id")
        .get()
        .await
        .unwrap_or_default();
    ok(rows)
}

/// `POST /customer/blogs/{slug}/comments`
pub async fn blog_comments_store(
    Params(slug): Params<String>,
    request: Request,
) -> (StatusCode, Json<Value>) {
    let Some(post) = find_published_blog(&slug).await else {
        return response_not_found();
    };

    let owner = resolve_cart_owner(request.headers()).await;
    let payload: BlogCommentRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid comment payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    if payload.comment.trim().is_empty() {
        return response_error("Comment is required.", StatusCode::UNPROCESSABLE_ENTITY, None);
    }

    match BlogComment::create()
        .blog_post_id(post.id)
        .client_id(owner.client_id)
        .author_name(payload.author_name.unwrap_or_else(|| "Reader".to_owned()))
        .comment(payload.comment.trim().to_owned())
        .is_approved(true)
        .await
    {
        Ok(created) => response_success(created, "Comment submitted.", StatusCode::CREATED),
        Err(err) => {
            tracing::error!(?err, "failed to create blog comment");
            response_error("Unable to submit comment.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

// ---------- Meta Feed & Social Providers ----------

/// `GET /customer/meta-feed`
pub async fn meta_feed() -> (StatusCode, Json<Value>) {
    let products = Product::query()
        .filter(col("status").eq("active"))
        .get()
        .await
        .unwrap_or_default();
    let variants = ProductVariant::query()
        .filter(col("is_active").eq(true))
        .get()
        .await
        .unwrap_or_default();

    let items: Vec<Value> = products
        .into_iter()
        .map(|p| {
            let v = variants.iter().find(|v| v.product_id == p.id);
            json!({
                "id": p.id,
                "title": p.name,
                "description": p.short_description,
                "image_link": storage_url(p.image.as_deref()),
                "price": v.map(|x| x.price).unwrap_or(0.0),
                "availability": if v.map(|x| x.stock).unwrap_or(0) > 0 { "in stock" } else { "out of stock" },
            })
        })
        .collect();

    ok(items)
}

/// `GET /customer/auth/social/providers`
pub async fn social_providers() -> (StatusCode, Json<Value>) {
    let env = laravel::config::Env::from_process();
    let google = env
        .get::<String>("GOOGLE_CLIENT_ID")
        .is_some_and(|s| !s.is_empty());
    let facebook = env
        .get::<String>("FACEBOOK_CLIENT_ID")
        .is_some_and(|s| !s.is_empty());

    response_success(
        json!({ "google": google, "facebook": facebook }),
        "Social login providers retrieved successfully.",
        StatusCode::OK,
    )
}

// ---------- Customer Chat (/customer/me/chat/*) ----------

async fn get_or_create_conversation(client_id: u64) -> laravel::Result<ChatConversation> {
    if let Some(conv) = ChatConversation::query()
        .filter(col("client_id").eq(client_id))
        .order_by("id")
        .first()
        .await?
    {
        return Ok(conv);
    }

    ChatConversation::create()
        .client_id(Some(client_id))
        .channel("web".to_owned())
        .status("open".to_owned())
        .await
}

/// `GET /customer/me/chat/conversation`
pub async fn chat_conversation(request: Request) -> (StatusCode, Json<Value>) {
    let Some(client_id) = authenticated_actor_id(request.headers()) else {
        return response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None);
    };

    match get_or_create_conversation(client_id).await {
        Ok(conv) => ok(conv),
        Err(err) => {
            tracing::error!(?err, "failed to load chat conversation");
            response_error("Unable to load conversation.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

/// `GET /customer/me/chat/messages`
pub async fn chat_messages(request: Request) -> (StatusCode, Json<Value>) {
    let Some(client_id) = authenticated_actor_id(request.headers()) else {
        return response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None);
    };

    let Ok(conv) = get_or_create_conversation(client_id).await else {
        return response_error("Unable to load messages.", StatusCode::INTERNAL_SERVER_ERROR, None);
    };

    let messages = ChatMessage::query()
        .filter(col("conversation_id").eq(conv.id))
        .order_by("id")
        .get()
        .await
        .unwrap_or_default();
    ok(messages)
}

/// `POST /customer/me/chat/send`
pub async fn chat_send(request: Request) -> (StatusCode, Json<Value>) {
    let Some(client_id) = authenticated_actor_id(request.headers()) else {
        return response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None);
    };

    let payload: ChatSendRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Message is required.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };
    if payload.message.trim().is_empty() {
        return response_error("Message cannot be empty.", StatusCode::UNPROCESSABLE_ENTITY, None);
    }

    let Ok(conv) = get_or_create_conversation(client_id).await else {
        return response_error("Unable to send message.", StatusCode::INTERNAL_SERVER_ERROR, None);
    };

    match ChatMessage::create()
        .conversation_id(conv.id)
        .sender_type("customer".to_owned())
        .message(payload.message.trim().to_owned())
        .await
    {
        Ok(msg) => response_success(msg, "Message sent.", StatusCode::CREATED),
        Err(err) => {
            tracing::error!(?err, "failed to save chat message");
            response_error("Unable to send message.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}
