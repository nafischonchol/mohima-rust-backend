use laravel::db::col;
use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::Value;

use crate::http::responses::{ok, ok_message, response_error, response_not_found, response_success};
use crate::models::{
    Admin, BlogCategory, BlogPost, Combo, Faq, LegalPage, ProductQuestion, ProductReview,
    SkinConcern, SkinType,
};

#[laravel::input]
#[derive(Debug)]
pub struct AdminUserRequest {
    pub name: String,
    pub email: String,
    pub password: Option<String>,
    pub phone: Option<String>,
    pub is_active: Option<bool>,
}

#[laravel::input]
#[derive(Debug)]
pub struct AdminSkinConcernRequest {
    pub name: String,
    pub slug: String,
    pub icon: Option<String>,
    pub accent: Option<String>,
    pub description: Option<String>,
    pub is_active: Option<bool>,
    pub sort_order: Option<i32>,
}

#[laravel::input]
#[derive(Debug)]
pub struct AdminSkinTypeRequest {
    pub name: String,
    pub slug: String,
    pub is_active: Option<bool>,
    pub sort_order: Option<i32>,
}

#[laravel::input]
#[derive(Debug)]
pub struct AdminFaqRequest {
    pub question: String,
    pub answer: String,
    pub category: Option<String>,
    pub sort_order: Option<i32>,
    pub is_active: Option<bool>,
}

#[laravel::input]
#[derive(Debug)]
pub struct AdminLegalPageRequest {
    pub title: String,
    pub slug: String,
    pub content: String,
    pub is_active: Option<bool>,
}

#[laravel::input]
#[derive(Debug)]
pub struct AdminBlogCategoryRequest {
    pub name: String,
    pub slug: String,
    pub is_active: Option<bool>,
}

#[laravel::input]
#[derive(Debug)]
pub struct AdminBlogPostRequest {
    pub blog_category_id: Option<u64>,
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub content: Option<String>,
    pub is_featured: Option<bool>,
    pub status: Option<String>,
}

#[laravel::input]
#[derive(Debug)]
pub struct AdminComboRequest {
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    pub price: f64,
    pub compare_at_price: Option<f64>,
    pub is_featured: Option<bool>,
    pub is_active: Option<bool>,
}

#[laravel::input]
#[derive(Debug)]
pub struct ModerationStatusRequest {
    pub status: String,
}

#[laravel::input]
#[derive(Debug)]
pub struct AnswerQuestionRequest {
    pub answer: String,
}

// ---------- Admin Users CRUD ----------

/// `GET /admin/users`
pub async fn users_index() -> (StatusCode, Json<Value>) {
    let rows = Admin::query().order_by("id").get().await.unwrap_or_default();
    ok(rows)
}

/// `GET /admin/users/{id}`
pub async fn users_show(Params(id): Params<u64>) -> (StatusCode, Json<Value>) {
    match Admin::find(id).await.ok().flatten() {
        Some(admin) => ok(admin),
        None => response_not_found(),
    }
}

/// `POST /admin/users`
pub async fn users_store(request: Request) -> (StatusCode, Json<Value>) {
    let payload: AdminUserRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid user payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    let pw = match payload.password.as_deref().filter(|s| s.len() >= 6) {
        Some(p) => p,
        None => {
            return response_error(
                "Password must be at least 6 characters.",
                StatusCode::UNPROCESSABLE_ENTITY,
                None,
            );
        }
    };

    let email = payload.email.trim().to_lowercase();
    if Admin::query()
        .filter(col("email").eq(email.as_str()))
        .first()
        .await
        .ok()
        .flatten()
        .is_some()
    {
        return response_error("Email already exists.", StatusCode::UNPROCESSABLE_ENTITY, None);
    }

    let Ok(hashed) = laravel::hash::make(pw).await else {
        return response_error(
            "Unable to hash password.",
            StatusCode::INTERNAL_SERVER_ERROR,
            None,
        );
    };

    match Admin::create()
        .name(payload.name.trim().to_owned())
        .email(email)
        .password(hashed)
        .phone(payload.phone)
        .is_active(payload.is_active.unwrap_or(true))
        .await
    {
        Ok(created) => response_success(created, "Admin user created.", StatusCode::CREATED),
        Err(err) => {
            tracing::error!(?err, "failed to create admin user");
            response_error("Unable to create user.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

/// `PUT|POST /admin/users/{id}`
pub async fn users_update(Params(id): Params<u64>, request: Request) -> (StatusCode, Json<Value>) {
    let Some(mut admin) = Admin::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    let payload: AdminUserRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid user payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    let next_phone = payload.phone.or_else(|| admin.phone.clone());
    let next_active = payload.is_active.unwrap_or(admin.is_active);
    let _ = Admin::update(&mut admin)
        .name(payload.name.trim().to_owned())
        .email(payload.email.trim().to_lowercase())
        .phone(next_phone)
        .is_active(next_active)
        .await;

    response_success(admin, "Admin user updated.", StatusCode::OK)
}

/// `DELETE /admin/users/{id}`
pub async fn users_destroy(Params(id): Params<u64>) -> (StatusCode, Json<Value>) {
    let Some(admin) = Admin::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    let _ = Admin::delete(admin).await;
    ok_message("Admin user deleted.")
}

// ---------- Skin Concerns & Skin Types ----------

pub async fn skin_concerns_index() -> (StatusCode, Json<Value>) {
    let rows = SkinConcern::query()
        .order_by("sort_order")
        .get()
        .await
        .unwrap_or_default();
    ok(rows)
}

pub async fn skin_concerns_store(request: Request) -> (StatusCode, Json<Value>) {
    let payload: AdminSkinConcernRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    match SkinConcern::create()
        .name(payload.name.trim().to_owned())
        .slug(payload.slug.trim().to_owned())
        .icon(payload.icon)
        .accent(payload.accent)
        .description(payload.description)
        .is_active(payload.is_active.unwrap_or(true))
        .sort_order(payload.sort_order.unwrap_or(0))
        .await
    {
        Ok(created) => response_success(created, "Skin concern created.", StatusCode::CREATED),
        Err(err) => {
            tracing::error!(?err, "failed to create skin concern");
            response_error("Unable to create skin concern.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

pub async fn skin_types_index() -> (StatusCode, Json<Value>) {
    let rows = SkinType::query()
        .order_by("sort_order")
        .get()
        .await
        .unwrap_or_default();
    ok(rows)
}

pub async fn skin_types_store(request: Request) -> (StatusCode, Json<Value>) {
    let payload: AdminSkinTypeRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    match SkinType::create()
        .name(payload.name.trim().to_owned())
        .slug(payload.slug.trim().to_owned())
        .is_active(payload.is_active.unwrap_or(true))
        .sort_order(payload.sort_order.unwrap_or(0))
        .await
    {
        Ok(created) => response_success(created, "Skin type created.", StatusCode::CREATED),
        Err(err) => {
            tracing::error!(?err, "failed to create skin type");
            response_error("Unable to create skin type.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

pub async fn skin_types_destroy(Params(id): Params<u64>) -> (StatusCode, Json<Value>) {
    let Some(row) = SkinType::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    let _ = SkinType::delete(row).await;
    ok_message("Skin type deleted.")
}

// ---------- FAQs & Legal Pages ----------

pub async fn faqs_index() -> (StatusCode, Json<Value>) {
    let rows = Faq::query()
        .order_by("sort_order")
        .get()
        .await
        .unwrap_or_default();
    ok(rows)
}

pub async fn faqs_store(request: Request) -> (StatusCode, Json<Value>) {
    let payload: AdminFaqRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid FAQ payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    match Faq::create()
        .question(payload.question.trim().to_owned())
        .answer(payload.answer.trim().to_owned())
        .category(payload.category)
        .sort_order(payload.sort_order.unwrap_or(0))
        .is_active(payload.is_active.unwrap_or(true))
        .await
    {
        Ok(created) => response_success(created, "FAQ created.", StatusCode::CREATED),
        Err(err) => {
            tracing::error!(?err, "failed to create faq");
            response_error("Unable to create FAQ.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

pub async fn faqs_destroy(Params(id): Params<u64>) -> (StatusCode, Json<Value>) {
    let Some(row) = Faq::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    let _ = Faq::delete(row).await;
    ok_message("FAQ deleted.")
}

pub async fn legal_pages_index() -> (StatusCode, Json<Value>) {
    let rows = LegalPage::query().order_by("id").get().await.unwrap_or_default();
    ok(rows)
}

pub async fn legal_pages_store(request: Request) -> (StatusCode, Json<Value>) {
    let payload: AdminLegalPageRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid legal page payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    match LegalPage::create()
        .title(payload.title.trim().to_owned())
        .slug(payload.slug.trim().to_owned())
        .content(payload.content)
        .is_active(payload.is_active.unwrap_or(true))
        .await
    {
        Ok(created) => response_success(created, "Legal page created.", StatusCode::CREATED),
        Err(err) => {
            tracing::error!(?err, "failed to create legal page");
            response_error("Unable to create legal page.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

// ---------- Blogs & Combos ----------

pub async fn blog_categories_index() -> (StatusCode, Json<Value>) {
    let rows = BlogCategory::query()
        .order_by("name")
        .get()
        .await
        .unwrap_or_default();
    ok(rows)
}

pub async fn blog_categories_store(request: Request) -> (StatusCode, Json<Value>) {
    let payload: AdminBlogCategoryRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid blog category payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    match BlogCategory::create()
        .name(payload.name.trim().to_owned())
        .slug(payload.slug.trim().to_owned())
        .is_active(payload.is_active.unwrap_or(true))
        .await
    {
        Ok(created) => response_success(created, "Blog category created.", StatusCode::CREATED),
        Err(err) => {
            tracing::error!(?err, "failed to create blog category");
            response_error("Unable to create blog category.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

pub async fn blogs_index() -> (StatusCode, Json<Value>) {
    let mut rows = BlogPost::query().order_by("id").get().await.unwrap_or_default();
    rows.reverse();
    let items: Vec<Value> = rows.iter().map(BlogPost::to_resource_json).collect();
    ok(items)
}

pub async fn blogs_store(request: Request) -> (StatusCode, Json<Value>) {
    let payload: AdminBlogPostRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid blog post payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    match BlogPost::create()
        .blog_category_id(payload.blog_category_id)
        .title(payload.title.trim().to_owned())
        .slug(payload.slug.trim().to_owned())
        .excerpt(payload.excerpt)
        .content(payload.content)
        .is_featured(payload.is_featured.unwrap_or(false))
        .status(payload.status.unwrap_or_else(|| "published".to_owned()))
        .await
    {
        Ok(created) => response_success(
            created.to_resource_json(),
            "Blog post created.",
            StatusCode::CREATED,
        ),
        Err(err) => {
            tracing::error!(?err, "failed to create blog post");
            response_error("Unable to create blog post.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

pub async fn blogs_destroy(Params(id): Params<u64>) -> (StatusCode, Json<Value>) {
    let Some(row) = BlogPost::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    let _ = BlogPost::delete(row).await;
    ok_message("Blog post deleted.")
}

pub async fn combos_index() -> (StatusCode, Json<Value>) {
    let mut rows = Combo::query().order_by("id").get().await.unwrap_or_default();
    rows.reverse();
    let items: Vec<Value> = rows.iter().map(Combo::to_resource_json).collect();
    ok(items)
}

pub async fn combos_store(request: Request) -> (StatusCode, Json<Value>) {
    let payload: AdminComboRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid combo payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    match Combo::create()
        .title(payload.title.trim().to_owned())
        .slug(payload.slug.trim().to_owned())
        .description(payload.description)
        .price(payload.price)
        .compare_at_price(payload.compare_at_price)
        .is_featured(payload.is_featured.unwrap_or(false))
        .is_active(payload.is_active.unwrap_or(true))
        .await
    {
        Ok(created) => response_success(
            created.to_resource_json(),
            "Combo created.",
            StatusCode::CREATED,
        ),
        Err(err) => {
            tracing::error!(?err, "failed to create combo");
            response_error("Unable to create combo.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

pub async fn combos_destroy(Params(id): Params<u64>) -> (StatusCode, Json<Value>) {
    let Some(row) = Combo::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    let _ = Combo::delete(row).await;
    ok_message("Combo deleted.")
}

// ---------- Reviews & Questions Moderation ----------

pub async fn reviews_index() -> (StatusCode, Json<Value>) {
    let mut rows = ProductReview::query()
        .order_by("id")
        .get()
        .await
        .unwrap_or_default();
    rows.reverse();
    ok(rows)
}

pub async fn reviews_update_status(
    Params(id): Params<u64>,
    request: Request,
) -> (StatusCode, Json<Value>) {
    let Some(mut row) = ProductReview::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    let payload: ModerationStatusRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid status payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };
    let _ = ProductReview::update(&mut row).status(payload.status).await;
    response_success(row, "Review status updated.", StatusCode::OK)
}

pub async fn questions_answer(
    Params(id): Params<u64>,
    request: Request,
) -> (StatusCode, Json<Value>) {
    let Some(mut row) = ProductQuestion::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    let payload: AnswerQuestionRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Answer is required.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };
    let _ = ProductQuestion::update(&mut row)
        .answer(Some(payload.answer.trim().to_owned()))
        .await;
    response_success(row, "Question answered.", StatusCode::OK)
}
