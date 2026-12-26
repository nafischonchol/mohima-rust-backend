use laravel::prelude::*;

use crate::http::handlers::{
    admin_auth, admin_content_crud, admin_courier, admin_crud, admin_operations, admin_remaining,
    admin_resources,
};
use crate::http::middleware::verify_admin_token;

pub fn routes(route: &mut Router) {
    route.post("/login", admin_auth::login);

    route.middleware(verify_admin_token).group(|r| {
        r.get("/dashboard", admin_resources::dashboard);
        r.get("/profile", admin_auth::profile);
        r.post("/profile", admin_auth::update_profile);

        r.get("/users", admin_content_crud::users_index);
        r.get("/users/{id}", admin_content_crud::users_show);
        r.post("/users", admin_content_crud::users_store);
        r.put("/users/{id}", admin_content_crud::users_update);
        r.post("/users/{id}", admin_content_crud::users_update);
        r.delete("/users/{id}", admin_content_crud::users_destroy);

        r.get("/orders", admin_resources::orders_index);
        r.get("/orders/{id}", admin_resources::order_show);
        r.post("/orders/{id}/status", admin_resources::order_update_status);

        r.get("/products", admin_resources::products_index);
        r.post("/products", admin_crud::products_store);
        r.get("/products/{id}", admin_crud::products_show);
        r.post("/products/{id}", admin_crud::products_update);
        r.delete("/products/{id}", admin_crud::products_destroy);

        r.get("/brands", admin_resources::brands_index);
        r.post("/brands", admin_resources::brands_store);
        r.put("/brands/{id}", admin_crud::brands_update);
        r.post("/brands/{id}", admin_crud::brands_update);

        r.get("/categories", admin_resources::categories_index);
        r.post("/categories", admin_resources::categories_store);
        r.put("/categories/{id}", admin_crud::categories_update);
        r.post("/categories/{id}", admin_crud::categories_update);
        r.patch(
            "/categories/{id}/toggle-header-menu",
            admin_crud::categories_toggle_header_menu,
        );
        r.post(
            "/categories/{id}/toggle-header-menu",
            admin_crud::categories_toggle_header_menu,
        );

        r.get("/skin-concerns", admin_content_crud::skin_concerns_index);
        r.post("/skin-concerns", admin_content_crud::skin_concerns_store);
        r.get("/skin-types", admin_content_crud::skin_types_index);
        r.post("/skin-types", admin_content_crud::skin_types_store);
        r.delete("/skin-types/{id}", admin_content_crud::skin_types_destroy);

        r.get("/banners", admin_crud::banners_index);
        r.post("/banners", admin_crud::banners_store);

        r.get("/coupons", admin_crud::coupons_index);
        r.post("/coupons", admin_crud::coupons_store);
        r.delete("/coupons/{id}", admin_crud::coupons_destroy);

        r.get("/faqs", admin_content_crud::faqs_index);
        r.post("/faqs", admin_content_crud::faqs_store);
        r.delete("/faqs/{id}", admin_content_crud::faqs_destroy);

        r.get("/legal-pages", admin_content_crud::legal_pages_index);
        r.post("/legal-pages", admin_content_crud::legal_pages_store);

        r.get("/blog-categories", admin_content_crud::blog_categories_index);
        r.post("/blog-categories", admin_content_crud::blog_categories_store);
        r.get("/blogs", admin_content_crud::blogs_index);
        r.post("/blogs", admin_content_crud::blogs_store);
        r.delete("/blogs/{id}", admin_content_crud::blogs_destroy);

        r.get("/combos", admin_content_crud::combos_index);
        r.post("/combos", admin_content_crud::combos_store);
        r.delete("/combos/{id}", admin_content_crud::combos_destroy);

        r.get("/reviews", admin_content_crud::reviews_index);
        r.post("/reviews/{id}/status", admin_content_crud::reviews_update_status);
        r.post("/questions/{id}/answer", admin_content_crud::questions_answer);

        r.get("/clients", admin_resources::clients_index);
        r.post("/clients/{id}/status", admin_crud::clients_update_status);

        r.get("/courier/providers", admin_courier::providers);
        r.post("/courier/orders/{id}/book", admin_courier::book_order);

        r.get("/ingredients", admin_operations::ingredients_index);
        r.post("/ingredients", admin_operations::ingredients_store);
        r.get("/attributes", admin_operations::attributes_index);
        r.post("/attributes", admin_operations::attributes_store);
        r.get("/units", admin_operations::units_index);
        r.post("/units", admin_operations::units_store);

        r.get("/accounts", admin_operations::accounts_index);
        r.post("/accounts", admin_operations::accounts_store);
        r.post("/accounts/{id}/add-funds", admin_operations::accounts_add_funds);
        r.get("/accounts/transactions", admin_operations::accounts_transactions);

        r.get("/purchases", admin_operations::purchases_index);
        r.post("/purchases", admin_operations::purchases_store);
        r.get("/adjustments", admin_operations::adjustments_index);
        r.post("/adjustments", admin_operations::adjustments_store);

        r.get("/customer-payments", admin_operations::customer_payments_index);
        r.post("/customer-payments", admin_operations::customer_payments_store);
        r.get("/supplier-payments", admin_operations::supplier_payments_index);
        r.post("/supplier-payments", admin_operations::supplier_payments_store);

        r.get("/settings/{key}", admin_operations::settings_show);
        r.post("/settings/{key}", admin_operations::settings_update);

        r.get("/banner-types", admin_remaining::banner_types);
        r.get("/storefront-settings", admin_remaining::storefront_settings_show);
        r.post("/storefront-settings", admin_remaining::storefront_settings_update);
        r.get("/shipping-settings", admin_remaining::shipping_settings_show);
        r.post("/shipping-settings", admin_remaining::shipping_settings_update);
        r.get("/seo-settings", admin_remaining::seo_settings_show);
        r.post("/seo-settings", admin_remaining::seo_settings_update);
        r.get("/business-profile", admin_remaining::business_profile_show);
        r.post("/business-profile", admin_remaining::business_profile_update);
        r.get("/home-value-props", admin_remaining::home_value_props_show);
        r.post("/home-value-props", admin_remaining::home_value_props_update);
        r.get("/courier-settings", admin_remaining::courier_settings_show);
        r.post("/courier-settings", admin_remaining::courier_settings_update);
        r.get("/ai-settings", admin_remaining::ai_settings_show);
        r.post("/ai-settings", admin_remaining::ai_settings_update);
        r.get("/social-auth-settings", admin_remaining::social_auth_settings_show);
        r.post("/social-auth-settings", admin_remaining::social_auth_settings_update);
        r.get("/social-settings", admin_remaining::social_settings_show);
        r.post("/social-settings", admin_remaining::social_settings_update);

        r.get("/customers", admin_remaining::customers_index);
        r.get("/suppliers", admin_remaining::suppliers_index);
        r.get("/locations/districts", admin_remaining::districts_index);
        r.get("/carts", admin_remaining::carts_index);
        r.get("/wishlists", admin_remaining::wishlists_index);
        r.get("/search-logs", admin_remaining::search_logs_index);
        r.get("/blog-posts", admin_content_crud::blogs_index);
        r.post("/blog-posts", admin_content_crud::blogs_store);
        r.delete("/blog-posts/{id}", admin_content_crud::blogs_destroy);
        r.get("/blog-comments", admin_remaining::blog_comments_index);
        r.delete("/blog-comments/{id}", admin_remaining::blog_comments_destroy);

        r.prefix("/live-chat").group(|lc| {
            lc.get("/conversations", admin_remaining::live_chat_conversations);
            lc.get("/conversations/{id}/messages", admin_remaining::live_chat_messages);
            lc.post("/conversations/{id}/reply", admin_remaining::live_chat_reply);
        });
    });
}
