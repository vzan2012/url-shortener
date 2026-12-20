use actix_web::{App, HttpResponse, HttpServer, Responder, get, post, web};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;

mod base62;

#[derive(Deserialize)]
struct ShortenRequest {
    url: String,
}

#[derive(Serialize)]
struct ShortenResponse {
    short_code: String,
    original_url: String,
}

#[derive(sqlx::FromRow)]
struct UrlRow {
    original_url: String,
}

#[get("/health")]
async fn health() -> impl Responder {
    HttpResponse::Ok().body("Server Health Ok")
}

fn is_valid_url(input: &str) -> bool {
    if input.len() > 2048 {
        return false;
    }

    match url::Url::parse(input) {
        Ok(parsed) => parsed.scheme() == "http" || parsed.scheme() == "https",
        Err(_) => false,
    }
}

#[post("/shorten")]
async fn shorten(pool: web::Data<SqlitePool>, body: web::Json<ShortenRequest>) -> impl Responder {
    if !is_valid_url(&body.url) {
        return HttpResponse::BadRequest().body("Invalid URL");
    }

    let mut tx = match pool.get_ref().begin().await {
        Ok(tx) => tx,
        Err(_) => return HttpResponse::InternalServerError().body("Database Error"),
    };

    let insert = sqlx::query("INSERT INTO urls (original_url) VALUES (?)")
        .bind(&body.url)
        .execute(&mut *tx)
        .await;

    let id = match insert {
        Ok(result) => result.last_insert_rowid(),
        Err(_) => return HttpResponse::InternalServerError().body("Database Error"),
    };

    let code = base62::encode(id as u64);

    let update = sqlx::query("UPDATE urls SET short_code = ? WHERE id = ?")
        .bind(&code)
        .bind(id)
        .execute(&mut *tx)
        .await;

    if update.is_err() {
        return HttpResponse::InternalServerError().body("Database Error");
    }

    if tx.commit().await.is_err() {
        return HttpResponse::InternalServerError().body("Database Error");
    }

    HttpResponse::Ok().json(ShortenResponse {
        short_code: code,
        original_url: body.url.clone(),
    })
}

#[get("/{code}")]
async fn redirect(pool: web::Data<SqlitePool>, path: web::Path<String>) -> impl Responder {
    let code = path.into_inner();

    let row = sqlx::query_as::<_, UrlRow>("SELECT original_url FROM urls WHERE short_code = ?")
        .bind(&code)
        .fetch_optional(pool.get_ref())
        .await;

    match row {
        Ok(Some(row)) => HttpResponse::Found()
            .insert_header(("Location", row.original_url))
            .finish(),
        Ok(None) => HttpResponse::NotFound().body("Short URL not found"),
        Err(_) => HttpResponse::InternalServerError().body("Database Error"),
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let pool = SqlitePoolOptions::new()
        .connect("sqlite://urls.db?mode=rwc")
        .await
        .expect("Failed to connect to the database");

    sqlx::query("CREATE TABLE IF NOT EXISTS urls (id INTEGER PRIMARY KEY AUTOINCREMENT, original_url TEXT NOT NULL, short_code TEXT UNIQUE, created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP)",
    ).execute(&pool).await.expect("Failed to create table");

    let pool_data = web::Data::new(pool);

    HttpServer::new(move || {
        App::new()
            .app_data(pool_data.clone())
            .service(health)
            .service(shorten)
            .service(redirect)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
