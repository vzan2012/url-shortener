mod base62;
mod cache;
mod error;
mod handlers;
mod models;
mod repository;
mod services;

use actix_cors::Cors;
use actix_web::{App, HttpServer, web};
use sqlx::sqlite::SqlitePoolOptions;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://urls.db?mode=rwc".to_string());
    let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());

    let cache = web::Data::new(cache::UrlCache::new());

    let pool = SqlitePoolOptions::new()
        .connect(&database_url)
        .await
        .expect("Failed to connect to the database");

    repository::init(&pool)
        .await
        .expect("Failed to create table");

    let pool_data = web::Data::new(pool);

    HttpServer::new(move || {
        App::new()
            .wrap(Cors::permissive())
            .app_data(pool_data.clone())
            .app_data(cache.clone())
            .service(handlers::health)
            .service(handlers::shorten)
            .service(handlers::redirect)
    })
    .bind(bind_addr)?
    .run()
    .await
}
