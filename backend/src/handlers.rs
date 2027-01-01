use crate::cache::UrlCache;
use crate::error::AppError;
use crate::models::{ShortenRequest, ShortenResponse};
use crate::{repository, services};
use actix_web::{HttpResponse, Responder, get, post, web};
use sqlx::SqlitePool;

#[get("/health")]
pub async fn health() -> impl Responder {
    HttpResponse::Ok().body("Server Health Ok")
}

#[post("/shorten")]
pub async fn shorten(
    pool: web::Data<SqlitePool>,
    body: web::Json<ShortenRequest>,
) -> Result<HttpResponse, AppError> {
    if !services::is_valid_url(&body.url) {
        return Err(AppError::InvalidUrl);
    }

    let code = repository::create_short_url(pool.get_ref(), &body.url).await?;

    Ok(HttpResponse::Ok().json(ShortenResponse {
        short_code: code,
        original_url: body.url.clone(),
    }))
}

#[get("/{code}")]
pub async fn redirect(
    pool: web::Data<SqlitePool>,
    cache: web::Data<UrlCache>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let code = path.into_inner();

    if let Some(url) = cache.get(&code) {
        // println!("Cache hit: {}", code);
        return Ok(HttpResponse::Found()
            .insert_header(("Location", url))
            .finish());
    }

    let url = repository::find_original_url(pool.get_ref(), &code)
        .await?
        .ok_or(AppError::NotFound)?;

    cache.insert(code, url.clone());

    Ok(HttpResponse::Found()
        .insert_header(("Location", url))
        .finish())
}
