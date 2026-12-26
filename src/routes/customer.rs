use laravel::prelude::*;

use crate::http::handlers::{
    admin_operations, customer_address, customer_auth, customer_brand, customer_cart,
    customer_category, customer_content, customer_engagement, customer_extras, customer_lookups,
    customer_order, customer_product, customer_profile, customer_remaining, customer_storefront,
};
use crate::http::middleware::verify_client_token;

pub fn public_routes(route: &mut Router) {
    route.prefix("/auth").group(|a| {
        a.post("/send-otp", customer_auth::send_otp);
        a.post("/login-otp", customer_auth::login_otp);
        a.post("/register-otp", customer_auth::register_otp);
        a.get("/social/providers", customer_extras::social_providers);
        a.post("/social/exchange", customer_remaining::social_exchange);
        a.get("/{provider}/redirect", customer_remaining::social_redirect);
        a.get("/{provider}/callback", customer_remaining::social_callback);
    });
    route.post("/register", customer_auth::register);
    route.post("/login", customer_auth::login);

    route.get("/storefront-settings", customer_storefront::storefront_settings);
    route.get("/business-profile", customer_storefront::business_profile);
    route.get("/shipping-settings", customer_storefront::shipping_settings);
    route.get("/seo-settings", customer_storefront::seo_settings);
    route.get("/seo-settings/indexnow-key", customer_remaining::indexnow_key);
    route.get("/home-value-props", customer_storefront::home_value_props);
    route.get("/banners/{type}", customer_storefront::banners_by_type);
    route.get("/home/above-the-fold", customer_storefront::above_the_fold);
    route.get("/home/curated-feed", customer_storefront::curated_feed);
    route.get("/home/catalog-feed", customer_storefront::catalog_feed);
    route.get("/visitor/session", customer_storefront::visitor_session);
    route.post("/visitor/attribution", customer_remaining::visitor_attribution);
    route.post("/analytics/track-event", customer_storefront::track_event);

    route.prefix("/cart").group(|c| {
        c.get("/", customer_cart::index);
        c.post("/", customer_cart::store);
        c.put("/{id}", customer_cart::update);
        c.delete("/{id}", customer_cart::destroy);
        c.delete("/", customer_cart::clear);
    });
    route.post("/orders", customer_order::store);

    route.get("/brands", customer_brand::index);
    route.get("/popular-brands", customer_brand::popular_brands);
    route.get("/popular-categories", customer_category::popular_categories);
    route.get("/menu-categories", customer_category::menu_categories);
    route.get("/category-landing/{slug}", customer_extras::category_landing);
    route.get("/skin-concerns", customer_lookups::skin_concerns);
    route.get("/skin-types", customer_lookups::skin_types);
    route.get("/districts", customer_lookups::districts);
    route.get("/attributes/{slug}/values", admin_operations::customer_attribute_values);

    route.get("/popular-products", customer_product::popular_products);
    route.get(
        "/best-selling-products",
        customer_product::best_selling_products,
    );
    route.get(
        "/new-arrival-products",
        customer_product::new_arrival_products,
    );
    route.get("/products/filter", customer_product::filter_products);
    route.get("/filterable-data", customer_remaining::filterable_data);
    route.get("/catalog/resolve", customer_extras::resolve_catalog_page);
    route.get(
        "/products/search-suggestions",
        customer_product::search_suggestions,
    );
    route.get("/brand/{brand_id}/products", customer_product::brand_products);
    route.get(
        "/category/{category_id}/products",
        customer_product::category_products,
    );
    route.get("/product/{slug_url}", customer_product::show);
    route.get("/product/{slug_url}/related", customer_extras::related_products);
    route.get("/product/{slug_url}/cross-links", customer_extras::cross_links);
    route.get(
        "/product/{slug_url}/review-eligibility",
        customer_extras::review_eligibility,
    );
    route.get("/product/{slug_url}/reviews", customer_engagement::reviews_index);
    route.post("/product/{slug_url}/reviews", customer_engagement::reviews_store);
    route.post("/reviews/{id}/helpful", customer_engagement::review_helpful);
    route.get("/product/{slug_url}/questions", customer_engagement::questions_index);
    route.post("/product/{slug_url}/questions", customer_engagement::questions_store);
    route.post("/questions/{id}/like", customer_engagement::question_like);

    route.post("/coupons/validate", customer_engagement::validate_coupon);
    route.get("/coupons/storefront-banner", customer_engagement::storefront_banner);
    route.get("/coupons/storefront-banners", customer_engagement::storefront_banners);

    route.get("/wishlist", customer_engagement::wishlist_index);
    route.post("/wishlist/toggle", customer_engagement::wishlist_toggle);

    route.get("/faqs", customer_engagement::faqs);
    route.get("/legal-pages/{slug}", customer_engagement::legal_page);
    route.post("/newsletter/subscribe", customer_engagement::newsletter_subscribe);
    route.get("/search/trending", customer_extras::trending_keywords);
    route.post("/search-logs/click", customer_extras::track_search_click);
    route.get("/meta-feed", customer_extras::meta_feed);
    route.get("/meta-feed/{chunk}", customer_remaining::meta_feed_chunk);

    route.get("/sitemap-data", customer_remaining::sitemap_index);
    route.get("/sitemap-data/products", customer_engagement::sitemap_products);
    route.get("/sitemap-data/categories", customer_engagement::sitemap_categories);
    route.get("/sitemap-data/brands", customer_engagement::sitemap_brands);
    route.get("/sitemap-data/concerns", customer_remaining::sitemap_concerns);
    route.get("/sitemap-data/skin-types", customer_remaining::sitemap_skin_types);
    route.get("/sitemap-data/combos", customer_remaining::sitemap_combos);

    route.prefix("/blogs").group(|b| {
        b.get("/", customer_content::blogs_index);
        b.get("/categories", customer_content::blog_categories);
        b.get("/featured", customer_content::blogs_featured);
        b.get("/recent", customer_content::blogs_recent);
        b.get("/{slug}", customer_content::blog_show);
        b.get("/{slug}/comments", customer_extras::blog_comments_index);
        b.post("/{slug}/comments", customer_extras::blog_comments_store);
    });

    route.prefix("/combos").group(|c| {
        c.get("/", customer_content::combos_index);
        c.get("/featured", customer_content::combos_featured);
        c.get("/{slug_url}", customer_content::combo_show);
    });
}

pub fn me_routes(route: &mut Router) {
    route.middleware(verify_client_token).group(|r| {
        r.post("/wishlist/merge", customer_engagement::wishlist_merge);
        r.prefix("/profile").group(|p| {
            p.get("/", customer_profile::show);
            p.put("/", customer_profile::update_profile);
            p.post("/", customer_profile::update_profile);
            p.post("/password/send-otp", customer_remaining::profile_password_send_otp);
            p.put("/password", customer_remaining::profile_update_password);
            p.post("/password", customer_remaining::profile_update_password);
        });

        r.prefix("/addresses").group(|a| {
            a.get("/", customer_address::index);
            a.post("/", customer_address::store);
            a.put("/{id}", customer_address::update);
            a.delete("/{id}", customer_address::destroy);
            a.put("/{id}/set-default", customer_address::set_default);
        });

        r.prefix("/orders").group(|o| {
            o.get("/", customer_order::index);
            o.get("/{id}", customer_order::show);
        });

        r.prefix("/chat").group(|ch| {
            ch.get("/conversation", customer_extras::chat_conversation);
            ch.get("/messages", customer_extras::chat_messages);
            ch.post("/send", customer_extras::chat_send);
            ch.post("/identify-image", customer_remaining::chat_identify_image);
        });
    });
}
