use laravel::testing::prelude::*;

use app::models::{
    Brand, Category, District, Product, ProductVariant, SkinConcern, SkinType,
};

#[laravel::test]
async fn customer_brands_and_popular_brands_return_expected_resources(app: Application) {
    Brand::create()
        .name("COSRX")
        .slug("cosrx")
        .icon(Some("brands/cosrx.webp".to_owned()))
        .is_active(true)
        .await
        .expect("create active brand");

    Brand::create()
        .name("Inactive Brand")
        .slug("inactive-brand")
        .is_active(false)
        .await
        .expect("create inactive brand");

    let res = app.get("/customer/brands?search=cos").await;
    res.assert_ok();
    let body = res.json();
    assert_eq!(body["status"], "success");
    assert_eq!(body["success"], true);
    let list = body["resources"].as_array().expect("brands array");
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["name"], "COSRX");
    assert_eq!(
        list[0]["icon"],
        "https://media.mohima.skin/brands/cosrx.webp"
    );

    let pop = app.get("/customer/popular-brands?per_page=5").await;
    pop.assert_ok();
    assert_eq!(pop.json()["resources"].as_array().unwrap().len(), 1);
}

#[laravel::test]
async fn customer_popular_and_menu_categories_build_tree(app: Application) {
    let parent = Category::create()
        .name("Cleanser")
        .slug("cleansers")
        .is_active(true)
        .is_header_menu(true)
        .await
        .expect("create parent category");

    Category::create()
        .name("Gel Cleanser")
        .slug("gel-cleanser")
        .parent_id(Some(parent.id))
        .is_active(true)
        .is_header_menu(false)
        .await
        .expect("create child category");

    let pop = app.get("/customer/popular-categories").await;
    pop.assert_ok();
    let pop_items = pop.json()["resources"]
        .as_array()
        .expect("popular categories")
        .clone();
    assert_eq!(pop_items.len(), 12);
    assert_eq!(pop_items[0]["id"], parent.id);
    assert_eq!(pop_items[0]["slug"], "cleansers");

    let menu = app.get("/customer/menu-categories").await;
    menu.assert_ok();
    let menu_items = menu.json()["resources"]
        .as_array()
        .expect("menu categories")
        .clone();
    assert_eq!(menu_items.len(), 1);
    assert_eq!(menu_items[0]["children"].as_array().unwrap().len(), 1);
    assert_eq!(menu_items[0]["children"][0]["slug"], "gel-cleanser");
}

#[laravel::test]
async fn customer_lookups_return_skin_concerns_skin_types_and_districts(app: Application) {
    SkinConcern::create()
        .name("Acne & Blemishes")
        .slug("acne-blemishes")
        .is_active(true)
        .sort_order(1)
        .await
        .expect("create skin concern");

    SkinType::create()
        .name("Oily")
        .slug("oily")
        .is_active(true)
        .sort_order(1)
        .await
        .expect("create skin type");

    District::create()
        .division_id(3)
        .name("Dhaka")
        .bn_name("ঢাকা")
        .await
        .expect("create district");

    let concerns = app.get("/customer/skin-concerns").await;
    concerns.assert_ok();
    assert_eq!(concerns.json()["resources"][0]["id"], "acne-blemishes");
    assert_eq!(
        concerns.json()["resources"][0]["sub_text"],
        "Targeted Skin Solution"
    );

    let types = app.get("/customer/skin-types").await;
    types.assert_ok();
    assert_eq!(types.json()["resources"][0]["slug"], "oily");

    let districts = app.get("/customer/districts").await;
    districts.assert_ok();
    assert_eq!(districts.json()["resources"][0]["name"], "Dhaka");
}

#[laravel::test]
async fn customer_products_listing_detail_and_search_work(app: Application) {
    let cat = Category::create()
        .name("Serums")
        .slug("serums")
        .is_active(true)
        .is_header_menu(true)
        .await
        .expect("create category");

    let brand = Brand::create()
        .name("Beauty of Joseon")
        .slug("beauty-of-joseon")
        .is_active(true)
        .await
        .expect("create brand");

    let product = Product::create()
        .name("Glow Serum Propolis")
        .slug("glow-serum-propolis")
        .description(Some("Brightening serum".to_owned()))
        .category_id(cat.id)
        .brand_id(Some(brand.id))
        .image(Some("products/glow.webp".to_owned()))
        .status("active".to_owned())
        .await
        .expect("create product");

    ProductVariant::create()
        .product_id(product.id)
        .sku("BOJ-GLOW-30ML")
        .price(1450.0)
        .discount_price(Some(1290.0))
        .stock(25)
        .is_active(true)
        .await
        .expect("create variant");

    // Listing with pagination
    let list = app.get("/customer/popular-products?per_page=10").await;
    list.assert_ok();
    let list_body = list.json();
    assert_eq!(list_body["resources"].as_array().unwrap().len(), 1);
    assert_eq!(list_body["resources"][0]["min_price"], 1450.0);
    assert_eq!(list_body["resources"][0]["min_discount_price"], 1290.0);
    assert_eq!(list_body["resources"][0]["total_stock"], 25);
    assert_eq!(list_body["pagination"]["total"], 1);

    // Search suggestions
    let suggest = app.get("/customer/products/search-suggestions?q=propolis").await;
    suggest.assert_ok();
    assert_eq!(suggest.json()["resources"].as_array().unwrap().len(), 1);

    // Product detail by {slug}-{id}
    let detail = app
        .get(&format!("/customer/product/glow-serum-propolis-{}", product.id))
        .await;
    detail.assert_ok();
    let detail_body = detail.json();
    assert_eq!(detail_body["resources"]["name"], "Glow Serum Propolis");
    assert_eq!(detail_body["resources"]["variants"].as_array().unwrap().len(), 1);
}

#[laravel::test]
async fn customer_storefront_and_home_feeds_return_expected_payloads(app: Application) {
    app.get("/customer/storefront-settings")
        .await
        .assert_ok();
    app.get("/customer/business-profile")
        .await
        .assert_ok();
    app.get("/customer/shipping-settings")
        .await
        .assert_ok();
    app.get("/customer/banners/hero")
        .await
        .assert_ok();

    let above = app.get("/customer/home/above-the-fold").await;
    above.assert_ok();
    assert!(above.json()["resources"]["popular_categories"].is_array());

    let curated = app.get("/customer/home/curated-feed").await;
    curated.assert_ok();
    assert!(curated.json()["resources"]["popular_products"].is_array());

    let catalog = app.get("/customer/home/catalog-feed").await;
    catalog.assert_ok();
    assert!(catalog.json()["pagination"].is_object());
}
