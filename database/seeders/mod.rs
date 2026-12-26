use laravel::db::{col, seeder};

use crate::models::{
    Admin, Banner, Brand, Category, District, Product, ProductVariant, SkinConcern, SkinType,
};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // 1. Default Admin
    if Admin::query()
        .filter(col("email").eq("admin@mohima.skin"))
        .first()
        .await?
        .is_none()
    {
        let password = laravel::hash::make("admin123").await?;
        Admin::create()
            .name("Mohima Admin")
            .email("admin@mohima.skin")
            .password(password)
            .is_active(true)
            .await?;
    }

    // 2. Brands
    let brand_defs = [
        ("COSRX", "cosrx"),
        ("Beauty of Joseon", "beauty-of-joseon"),
        ("Anua", "anua"),
    ];
    let mut cosrx_id = None;
    let mut boj_id = None;
    for (name, slug) in brand_defs {
        let brand = match Brand::query().filter(col("slug").eq(slug)).first().await? {
            Some(b) => b,
            None => {
                Brand::create()
                    .name(name)
                    .slug(slug)
                    .is_active(true)
                    .await?
            }
        };
        if slug == "cosrx" {
            cosrx_id = Some(brand.id);
        } else if slug == "beauty-of-joseon" {
            boj_id = Some(brand.id);
        }
    }

    // 3. Categories
    let cat_defs = [
        ("Cleanser", "cleansers"),
        ("Toner & Mist", "toners-mists"),
        ("Serum & Ampoule", "serums-ampoules"),
        ("Moisturizer", "moisturizers-creams"),
        ("Sun Care", "sun-care"),
    ];
    let mut serum_cat_id = 1;
    let mut moist_cat_id = 1;
    for (name, slug) in cat_defs {
        let cat = match Category::query().filter(col("slug").eq(slug)).first().await? {
            Some(c) => c,
            None => {
                Category::create()
                    .name(name)
                    .slug(slug)
                    .is_active(true)
                    .is_header_menu(true)
                    .await?
            }
        };
        if slug == "serums-ampoules" {
            serum_cat_id = cat.id;
        } else if slug == "moisturizers-creams" {
            moist_cat_id = cat.id;
        }
    }

    // 4. Skin Concerns & Skin Types
    for (idx, (name, slug)) in [
        ("Acne & Blemishes", "acne-blemishes"),
        ("Dryness & Hydration", "dryness-hydration"),
        ("Dark Spots & Pigmentation", "dark-spots"),
    ]
    .into_iter()
    .enumerate()
    {
        if SkinConcern::query()
            .filter(col("slug").eq(slug))
            .first()
            .await?
            .is_none()
        {
            SkinConcern::create()
                .name(name)
                .slug(slug)
                .is_active(true)
                .sort_order((idx + 1) as i32)
                .await?;
        }
    }

    for (idx, (name, slug)) in [
        ("Oily", "oily"),
        ("Dry", "dry"),
        ("Combination", "combination"),
        ("Sensitive", "sensitive"),
    ]
    .into_iter()
    .enumerate()
    {
        if SkinType::query()
            .filter(col("slug").eq(slug))
            .first()
            .await?
            .is_none()
        {
            SkinType::create()
                .name(name)
                .slug(slug)
                .is_active(true)
                .sort_order((idx + 1) as i32)
                .await?;
        }
    }

    // 5. Districts
    for (div_id, name, bn_name) in [
        (3, "Dhaka", "ঢাকা"),
        (1, "Chattogram", "চট্টগ্রাম"),
        (6, "Sylhet", "সিলেট"),
    ] {
        if District::query()
            .filter(col("name").eq(name))
            .first()
            .await?
            .is_none()
        {
            District::create()
                .division_id(div_id)
                .name(name)
                .bn_name(bn_name)
                .await?;
        }
    }

    // 6. Products & Variants
    let product_defs = [
        (
            "Glow Serum Propolis + Niacinamide",
            "glow-serum-propolis",
            serum_cat_id,
            boj_id,
            "BOJ-GLOW-30ML",
            1450.0,
            Some(1290.0),
        ),
        (
            "Advanced Snail 92 All In One Cream",
            "snail-92-all-in-one-cream",
            moist_cat_id,
            cosrx_id,
            "COSRX-SNAIL-100G",
            1850.0,
            Some(1590.0),
        ),
    ];

    for (name, slug, cat_id, brand_id, sku, price, discount) in product_defs {
        if Product::query()
            .filter(col("slug").eq(slug))
            .first()
            .await?
            .is_none()
        {
            let p = Product::create()
                .name(name)
                .slug(slug)
                .short_description(Some("100% Authentic K-Beauty Essential".to_owned()))
                .category_id(cat_id)
                .brand_id(brand_id)
                .status("active".to_owned())
                .await?;

            ProductVariant::create()
                .product_id(p.id)
                .sku(sku)
                .price(price)
                .discount_price(discount)
                .stock(30)
                .is_active(true)
                .await?;
        }
    }

    // 7. Hero Banner
    if Banner::query()
        .filter(col("type").eq("hero"))
        .first()
        .await?
        .is_none()
    {
        Banner::create()
            .r#type("hero".to_owned())
            .title(Some("Authentic K-Beauty in Bangladesh".to_owned()))
            .subtitle(Some("Curated routines powered by Mohima Rust API".to_owned()))
            .button_text(Some("Shop Now".to_owned()))
            .link(Some("/shop".to_owned()))
            .is_active(true)
            .sort_order(1)
            .await?;
    }

    Ok(())
}
