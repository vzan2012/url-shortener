mod base62;
mod error;
mod handlers;
mod models;
mod repository;
mod services;

use actix_web::{App, HttpServer, web};
use sqlx::sqlite::SqlitePoolOptions;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let pool = SqlitePoolOptions::new()
        .connect("sqlite://urls.db?mode=rwc")
        .await
        .expect("Failed to connect to the database");

    repository::init(&pool)
        .await
        .expect("Failed to create table");

    let pool_data = web::Data::new(pool);

    HttpServer::new(move || {
        App::new()
            .app_data(pool_data.clone())
            .service(handlers::health)
            .service(handlers::shorten)
            .service(handlers::redirect)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
