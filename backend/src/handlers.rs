use actix_web::{HttpResponse, Responder, get, post, web};
use sqlx::SqlitePool;

use crate::models::{ShortenRequest, ShortenResponse};
use crate::{repository, services};

#[get("/health")]
pub async fn health() -> impl Responder {
    HttpResponse::Ok().body("Server Health Ok")
}

#[post("/shorten")]
pub async fn shorten(
    pool: web::Data<SqlitePool>,
    body: web::Json<ShortenRequest>,
) -> impl Responder {
    if !services::is_valid_url(&body.url) {
        return HttpResponse::BadRequest().body("Invalid URL");
    }

    match repository::create_short_url(pool.get_ref(), &body.url).await {
        Ok(code) => HttpResponse::Ok().json(ShortenResponse {
            short_code: code,
            original_url: body.url.clone(),
        }),
        Err(_) => HttpResponse::InternalServerError().body("Database Error"),
    }
}

#[get("/{code}")]
pub async fn redirect(pool: web::Data<SqlitePool>, path: web::Path<String>) -> impl Responder {
    let code = path.into_inner();

    match repository::find_original_url(pool.get_ref(), &code).await {
        Ok(Some(url)) => HttpResponse::Found()
            .insert_header(("Location", url))
            .finish(),
        Ok(None) => HttpResponse::NotFound().body("Short URL not found"),
        Err(_) => HttpResponse::InternalServerError().body("Database Error"),
    }
}
