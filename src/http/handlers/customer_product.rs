use std::collections::HashMap;

use laravel::db::col;
use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::responses::{
    PaginationMeta, extract_id_from_slug, ok, response_error, response_not_found,
    response_success, storage_url,
};
use crate::models::{Brand, Category, Product, ProductVariant};

#[laravel::query]
#[derive(Debug, Default)]
pub struct ProductListQuery {
    pub page: Option<u64>,
    pub per_page: Option<u64>,
    pub search: Option<String>,
    pub q: Option<String>,
    pub category_id: Option<u64>,
    pub brand_id: Option<u64>,
    pub sort: Option<String>,
}

/// Batch-load variants, categories, and brands in parallel (zero N+1 queries).
async fn hydrate_product_cards(products: &[Product]) -> laravel::Result<Vec<Value>> {
    if products.is_empty() {
        return Ok(Vec::new());
    }

    let (variants, categories, brands) = tokio::try_join!(
        ProductVariant::query().filter(col("is_active").eq(true)).get(),
        Category::query().get(),
        Brand::query().get(),
    )?;

    let mut variants_by_product: HashMap<u64, Vec<&ProductVariant>> = HashMap::new();
    for v in &variants {
        variants_by_product.entry(v.product_id).or_default().push(v);
    }

    let categories_by_id: HashMap<u64, &Category> =
        categories.iter().map(|c| (c.id, c)).collect();
    let brands_by_id: HashMap<u64, &Brand> = brands.iter().map(|b| (b.id, b)).collect();

    Ok(products
        .iter()
        .map(|p| {
            let prod_variants = variants_by_product
                .get(&p.id)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let cat = categories_by_id.get(&p.category_id).copied();
            let brand = p.brand_id.and_then(|bid| brands_by_id.get(&bid).copied());
            p.to_card_json(prod_variants, cat, brand)
        })
        .collect())
}

pub async fn load_active_products_page(
    per_page: u64,
    page: u64,
    filter_category: Option<u64>,
    filter_brand: Option<u64>,
    search: Option<&str>,
) -> laravel::Result<(Vec<Value>, PaginationMeta)> {
    let mut query = Product::query()
        .filter(col("status").eq("active"))
        .order_by("id");

    if let Some(cid) = filter_category {
        query = query.filter(col("category_id").eq(cid));
    }
    if let Some(bid) = filter_brand {
        query = query.filter(col("brand_id").eq(bid));
    }

    let mut products = query.get().await?;
    products.reverse();

    if let Some(term) = search.map(str::trim).filter(|s| !s.is_empty()) {
        let needle = term.to_lowercase();
        products.retain(|p| {
            p.name.to_lowercase().contains(&needle)
                || p.slug.to_lowercase().contains(&needle)
                || p.bangla_name
                    .as_deref()
                    .is_some_and(|bn| bn.to_lowercase().contains(&needle))
        });
    }

    let total = products.len() as u64;
    let per_page = per_page.clamp(1, 60);
    let last_page = std::cmp::max(1, total.div_ceil(per_page));
    let current_page = page.clamp(1, last_page);
    let offset = ((current_page - 1) * per_page) as usize;

    let slice: Vec<Product> = products
        .into_iter()
        .skip(offset)
        .take(per_page as usize)
        .collect();

    let items = hydrate_product_cards(&slice).await?;
    let pagination = PaginationMeta {
        current_page,
        last_page,
        per_page,
        total,
    };

    Ok((items, pagination))
}

async fn serve_product_collection(
    request: Request,
    filter_category: Option<u64>,
    filter_brand: Option<u64>,
) -> (StatusCode, Json<Value>) {
    let qp: ProductListQuery = request.query().await.unwrap_or_default();
    let per_page = qp.per_page.unwrap_or(12);
    let page = qp.page.unwrap_or(1);
    let search = qp.search.as_deref().or(qp.q.as_deref());

    match load_active_products_page(
        per_page,
        page,
        filter_category.or(qp.category_id),
        filter_brand.or(qp.brand_id),
        search,
    )
    .await
    {
        Ok((items, pagination)) => response_success(
            json!({
                "items": items,
                "pagination": pagination,
            }),
            "Success",
            StatusCode::OK,
        ),
        Err(err) => {
            tracing::error!(?err, "failed to load products");
            response_error(
                "Unable to fetch products.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            )
        }
    }
}

/// `GET /customer/popular-products`
pub async fn popular_products(request: Request) -> (StatusCode, Json<Value>) {
    serve_product_collection(request, None, None).await
}

/// `GET /customer/best-selling-products`
pub async fn best_selling_products(request: Request) -> (StatusCode, Json<Value>) {
    serve_product_collection(request, None, None).await
}

/// `GET /customer/new-arrival-products`
pub async fn new_arrival_products(request: Request) -> (StatusCode, Json<Value>) {
    serve_product_collection(request, None, None).await
}

/// `GET /customer/products/filter`
pub async fn filter_products(request: Request) -> (StatusCode, Json<Value>) {
    serve_product_collection(request, None, None).await
}

/// `GET /customer/home/catalog-feed`
pub async fn catalog_feed(request: Request) -> (StatusCode, Json<Value>) {
    serve_product_collection(request, None, None).await
}

/// `GET /customer/brand/{brand_id}/products`
pub async fn brand_products(
    Params(brand_id): Params<u64>,
    request: Request,
) -> (StatusCode, Json<Value>) {
    serve_product_collection(request, None, Some(brand_id)).await
}

/// `GET /customer/category/{category_id}/products`
pub async fn category_products(
    Params(category_id): Params<u64>,
    request: Request,
) -> (StatusCode, Json<Value>) {
    serve_product_collection(request, Some(category_id), None).await
}

/// `GET /customer/products/search-suggestions`
pub async fn search_suggestions(request: Request) -> (StatusCode, Json<Value>) {
    let qp: ProductListQuery = request.query().await.unwrap_or_default();
    let needle = qp
        .q
        .as_deref()
        .or(qp.search.as_deref())
        .map(str::trim)
        .unwrap_or("");

    if needle.is_empty() {
        return ok(Vec::<Value>::new());
    }

    match load_active_products_page(8, 1, None, None, Some(needle)).await {
        Ok((items, _)) => ok(items),
        Err(err) => {
            tracing::error!(?err, "failed to load search suggestions");
            response_error(
                "Unable to fetch search suggestions.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            )
        }
    }
}

/// `GET /customer/product/{slug_url}`
pub async fn show(Params(slug_url): Params<String>) -> (StatusCode, Json<Value>) {
    let product = match extract_id_from_slug(&slug_url) {
        Some(id) => Product::query()
            .filter(col("id").eq(id))
            .filter(col("status").eq("active"))
            .first()
            .await
            .ok()
            .flatten(),
        None => Product::query()
            .filter(col("slug").eq(slug_url.as_str()))
            .filter(col("status").eq("active"))
            .first()
            .await
            .ok()
            .flatten(),
    };

    let Some(product) = product else {
        return response_not_found();
    };

    let (variants_res, category_res, brand_res) = tokio::join!(
        ProductVariant::query()
            .filter(col("product_id").eq(product.id))
            .filter(col("is_active").eq(true))
            .get(),
        Category::find(product.category_id),
        async {
            match product.brand_id {
                Some(bid) => Brand::find(bid).await,
                None => Ok(None),
            }
        }
    );

    let variants = variants_res.unwrap_or_default();
    let variant_refs: Vec<&ProductVariant> = variants.iter().collect();
    let category = category_res.ok().flatten();
    let brand = brand_res.ok().flatten();

    let mut detail = product.to_card_json(&variant_refs, category.as_ref(), brand.as_ref());
    if let Value::Object(ref mut map) = detail {
        map.insert(
            "description".to_owned(),
            json!(product.description),
        );
        map.insert(
            "short_description".to_owned(),
            json!(product.short_description),
        );
        map.insert(
            "bangla_name".to_owned(),
            json!(product.bangla_name),
        );
        map.insert(
            "image".to_owned(),
            json!(storage_url(product.image.as_deref())),
        );
        map.insert(
            "variants".to_owned(),
            json!(
                variants
                    .iter()
                    .map(ProductVariant::to_resource_json)
                    .collect::<Vec<_>>()
            ),
        );
        map.insert("meta_title".to_owned(), json!(product.meta_title));
        map.insert(
            "meta_description".to_owned(),
            json!(product.meta_description),
        );
        map.insert(
            "meta_keywords".to_owned(),
            product.meta_keywords.clone().unwrap_or_else(|| json!([])),
        );
    }

    ok(detail)
}
