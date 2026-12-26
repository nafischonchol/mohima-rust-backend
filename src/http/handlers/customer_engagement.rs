use laravel::db::col;
use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::auth::authenticated_actor_id;
use crate::http::handlers::customer_cart::resolve_cart_owner;
use crate::http::responses::{
    extract_id_from_slug, ok, ok_message, response_error, response_not_found, response_success,
    storage_url,
};
use crate::models::{
    Brand, Category, Coupon, Faq, LegalPage, Product, ProductQuestion, ProductReview, Wishlist,
};

#[laravel::input]
#[derive(Debug)]
pub struct ValidateCouponRequest {
    pub code: String,
    pub subtotal: Option<f64>,
}

#[laravel::input]
#[derive(Debug)]
pub struct ToggleWishlistRequest {
    pub product_id: u64,
}

#[laravel::input]
#[derive(Debug)]
pub struct CreateReviewRequest {
    pub rating: i32,
    pub comment: Option<String>,
    pub reviewer_name: Option<String>,
}

#[laravel::input]
#[derive(Debug)]
pub struct CreateQuestionRequest {
    pub question: String,
    pub asker_name: Option<String>,
}

#[laravel::input]
#[derive(Debug)]
pub struct NewsletterRequest {
    pub email: String,
}

// ---------- Coupons ----------

/// `POST /customer/coupons/validate`
pub async fn validate_coupon(request: Request) -> (StatusCode, Json<Value>) {
    let payload: ValidateCouponRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid coupon payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    let code = payload.code.trim().to_uppercase();
    if code.is_empty() {
        return response_error("Coupon code is required.", StatusCode::UNPROCESSABLE_ENTITY, None);
    }

    let Some(coupon) = Coupon::query()
        .filter(col("code").eq(code.as_str()))
        .filter(col("is_active").eq(true))
        .first()
        .await
        .ok()
        .flatten()
    else {
        return response_error("Invalid or expired coupon code.", StatusCode::UNPROCESSABLE_ENTITY, None);
    };

    let now: laravel::time::Timestamp = laravel::now().into();
    if coupon.starts_at.is_some_and(|s| s > now) || coupon.expires_at.is_some_and(|e| e < now) {
        return response_error("This coupon is not active right now.", StatusCode::UNPROCESSABLE_ENTITY, None);
    }

    let subtotal = payload.subtotal.unwrap_or(0.0).max(0.0);
    if subtotal < coupon.min_order_amount {
        return response_error(
            format!("Minimum order amount of {} required.", coupon.min_order_amount),
            StatusCode::UNPROCESSABLE_ENTITY,
            None,
        );
    }

    let raw_discount = if coupon.r#type == "percentage" {
        subtotal * (coupon.value / 100.0)
    } else {
        coupon.value
    };
    let capped = match coupon.max_discount_amount {
        Some(max) if max > 0.0 => raw_discount.min(max),
        _ => raw_discount,
    };
    let discount_amount = capped.min(subtotal).max(0.0);

    response_success(
        json!({
            "coupon": coupon,
            "discount_amount": discount_amount,
        }),
        "Coupon applied successfully.",
        StatusCode::OK,
    )
}

/// `GET /customer/coupons/storefront-banner`
pub async fn storefront_banner() -> (StatusCode, Json<Value>) {
    let banner = Coupon::query()
        .filter(col("is_active").eq(true))
        .filter(col("show_in_storefront_banner").eq(true))
        .order_by("id")
        .first()
        .await
        .ok()
        .flatten();
    ok(banner)
}

/// `GET /customer/coupons/storefront-banners`
pub async fn storefront_banners() -> (StatusCode, Json<Value>) {
    let banners = Coupon::query()
        .filter(col("is_active").eq(true))
        .filter(col("show_in_storefront_banner").eq(true))
        .order_by("id")
        .get()
        .await
        .unwrap_or_default();
    ok(banners)
}

// ---------- Wishlist ----------

/// `GET /customer/wishlist`
pub async fn wishlist_index(request: Request) -> (StatusCode, Json<Value>) {
    let owner = resolve_cart_owner(request.headers()).await;
    let items = if let Some(cid) = owner.client_id {
        Wishlist::query()
            .filter(col("client_id").eq(cid))
            .get()
            .await
            .unwrap_or_default()
    } else {
        Wishlist::query()
            .filter(col("guest_token").eq(owner.visitor_id.as_str()))
            .get()
            .await
            .unwrap_or_default()
    };

    ok(items)
}

/// `POST /customer/wishlist/toggle`
pub async fn wishlist_toggle(request: Request) -> (StatusCode, Json<Value>) {
    let owner = resolve_cart_owner(request.headers()).await;
    let payload: ToggleWishlistRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid wishlist payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    if Product::find(payload.product_id).await.ok().flatten().is_none() {
        return response_not_found();
    }

    let existing = if let Some(cid) = owner.client_id {
        Wishlist::query()
            .filter(col("client_id").eq(cid))
            .filter(col("product_id").eq(payload.product_id))
            .first()
            .await
            .ok()
            .flatten()
    } else {
        Wishlist::query()
            .filter(col("guest_token").eq(owner.visitor_id.as_str()))
            .filter(col("product_id").eq(payload.product_id))
            .first()
            .await
            .ok()
            .flatten()
    };

    if let Some(row) = existing {
        let _ = Wishlist::delete(row).await;
        return response_success(
            json!({ "in_wishlist": false, "product_id": payload.product_id }),
            "Removed from wishlist.",
            StatusCode::OK,
        );
    }

    match Wishlist::create()
        .client_id(owner.client_id)
        .guest_token(if owner.client_id.is_none() {
            Some(owner.visitor_id)
        } else {
            None
        })
        .product_id(payload.product_id)
        .await
    {
        Ok(_) => response_success(
            json!({ "in_wishlist": true, "product_id": payload.product_id }),
            "Added to wishlist.",
            StatusCode::CREATED,
        ),
        Err(err) => {
            tracing::error!(?err, "failed to toggle wishlist");
            response_error("Unable to update wishlist.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

/// `POST /customer/me/wishlist/merge`
pub async fn wishlist_merge(request: Request) -> (StatusCode, Json<Value>) {
    let Some(client_id) = authenticated_actor_id(request.headers()) else {
        return response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None);
    };

    let visitor_id = request
        .headers()
        .get("x-visitor-id")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .unwrap_or("");

    if !visitor_id.is_empty() {
        let guest_rows = Wishlist::query()
            .filter(col("guest_token").eq(visitor_id))
            .get()
            .await
            .unwrap_or_default();

        for mut row in guest_rows {
            let exists = Wishlist::query()
                .filter(col("client_id").eq(client_id))
                .filter(col("product_id").eq(row.product_id))
                .first()
                .await
                .ok()
                .flatten()
                .is_some();

            if exists {
                let _ = Wishlist::delete(row).await;
            } else {
                let _ = Wishlist::update(&mut row)
                    .client_id(Some(client_id))
                    .guest_token(None::<String>)
                    .await;
            }
        }
    }

    ok_message("Wishlist merged successfully.")
}

// ---------- Reviews & Questions ----------

async fn resolve_product_id(slug_url: &str) -> Option<u64> {
    if let Some(id) = extract_id_from_slug(slug_url) {
        return Product::find(id).await.ok().flatten().map(|p| p.id);
    }
    Product::query()
        .filter(col("slug").eq(slug_url))
        .first()
        .await
        .ok()
        .flatten()
        .map(|p| p.id)
}

/// `GET /customer/product/{slug_url}/reviews`
pub async fn reviews_index(Params(slug_url): Params<String>) -> (StatusCode, Json<Value>) {
    let Some(product_id) = resolve_product_id(&slug_url).await else {
        return response_not_found();
    };

    let reviews = ProductReview::query()
        .filter(col("product_id").eq(product_id))
        .filter(col("status").eq("approved"))
        .order_by("id")
        .get()
        .await
        .unwrap_or_default();
    ok(reviews)
}

/// `POST /customer/product/{slug_url}/reviews`
pub async fn reviews_store(Params(slug_url): Params<String>, request: Request) -> (StatusCode, Json<Value>) {
    let Some(product_id) = resolve_product_id(&slug_url).await else {
        return response_not_found();
    };
    let owner = resolve_cart_owner(request.headers()).await;
    let payload: CreateReviewRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid review payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    if !(1..=5).contains(&payload.rating) {
        return response_error(
            "Rating must be between 1 and 5.",
            StatusCode::UNPROCESSABLE_ENTITY,
            None,
        );
    }

    match ProductReview::create()
        .product_id(product_id)
        .client_id(owner.client_id)
        .reviewer_name(payload.reviewer_name.or_else(|| Some("Verified Customer".to_owned())))
        .rating(payload.rating)
        .comment(payload.comment)
        .helpful_count(0)
        .status("approved".to_owned())
        .await
    {
        Ok(created) => response_success(created, "Review submitted successfully.", StatusCode::CREATED),
        Err(err) => {
            tracing::error!(?err, "failed to create review");
            response_error("Unable to submit review.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

/// `POST /customer/reviews/{id}/helpful`
pub async fn review_helpful(Params(id): Params<u64>) -> (StatusCode, Json<Value>) {
    let Some(mut review) = ProductReview::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    let next_count = review.helpful_count + 1;
    let _ = ProductReview::update(&mut review).helpful_count(next_count).await;
    ok(review)
}

/// `GET /customer/product/{slug_url}/questions`
pub async fn questions_index(Params(slug_url): Params<String>) -> (StatusCode, Json<Value>) {
    let Some(product_id) = resolve_product_id(&slug_url).await else {
        return response_not_found();
    };

    let questions = ProductQuestion::query()
        .filter(col("product_id").eq(product_id))
        .filter(col("is_published").eq(true))
        .order_by("id")
        .get()
        .await
        .unwrap_or_default();
    ok(questions)
}

/// `POST /customer/product/{slug_url}/questions`
pub async fn questions_store(Params(slug_url): Params<String>, request: Request) -> (StatusCode, Json<Value>) {
    let Some(product_id) = resolve_product_id(&slug_url).await else {
        return response_not_found();
    };
    let owner = resolve_cart_owner(request.headers()).await;
    let payload: CreateQuestionRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid question payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    if payload.question.trim().is_empty() {
        return response_error("Question is required.", StatusCode::UNPROCESSABLE_ENTITY, None);
    }

    match ProductQuestion::create()
        .product_id(product_id)
        .client_id(owner.client_id)
        .asker_name(payload.asker_name.or_else(|| Some("Customer".to_owned())))
        .question(payload.question.trim().to_owned())
        .likes_count(0)
        .is_published(true)
        .await
    {
        Ok(created) => response_success(created, "Question submitted successfully.", StatusCode::CREATED),
        Err(err) => {
            tracing::error!(?err, "failed to create question");
            response_error("Unable to submit question.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

/// `POST /customer/questions/{id}/like`
pub async fn question_like(Params(id): Params<u64>) -> (StatusCode, Json<Value>) {
    let Some(mut question) = ProductQuestion::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    let next_count = question.likes_count + 1;
    let _ = ProductQuestion::update(&mut question).likes_count(next_count).await;
    ok(question)
}

// ---------- FAQs, Legal Pages, Newsletter, Sitemaps ----------

/// `GET /customer/faqs`
pub async fn faqs() -> (StatusCode, Json<Value>) {
    let rows = Faq::query()
        .filter(col("is_active").eq(true))
        .order_by("sort_order")
        .get()
        .await
        .unwrap_or_default();
    ok(rows)
}

/// `GET /customer/legal-pages/{slug}`
pub async fn legal_page(Params(slug): Params<String>) -> (StatusCode, Json<Value>) {
    let Some(page) = LegalPage::query()
        .filter(col("slug").eq(slug.as_str()))
        .filter(col("is_active").eq(true))
        .first()
        .await
        .ok()
        .flatten()
    else {
        return response_not_found();
    };
    ok(page)
}

/// `POST /customer/newsletter/subscribe`
pub async fn newsletter_subscribe(request: Request) -> (StatusCode, Json<Value>) {
    let payload: NewsletterRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Valid email is required.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };
    if !payload.email.contains('@') {
        return response_error("Valid email is required.", StatusCode::UNPROCESSABLE_ENTITY, None);
    }
    ok_message("Subscribed to newsletter successfully.")
}

/// `GET /customer/sitemap-data/products`
pub async fn sitemap_products() -> (StatusCode, Json<Value>) {
    let products = Product::query()
        .filter(col("status").eq("active"))
        .get()
        .await
        .unwrap_or_default();

    let items: Vec<Value> = products
        .into_iter()
        .map(|p| {
            json!({
                "id": p.id,
                "slug_url": p.slug_url(),
                "image": storage_url(p.image.as_deref()),
                "updated_at": p.updated_at,
            })
        })
        .collect();
    ok(items)
}

/// `GET /customer/sitemap-data/categories`
pub async fn sitemap_categories() -> (StatusCode, Json<Value>) {
    let cats = Category::query()
        .filter(col("is_active").eq(true))
        .get()
        .await
        .unwrap_or_default();
    ok(cats)
}

/// `GET /customer/sitemap-data/brands`
pub async fn sitemap_brands() -> (StatusCode, Json<Value>) {
    let brands = Brand::query()
        .filter(col("is_active").eq(true))
        .get()
        .await
        .unwrap_or_default();
    ok(brands)
}
