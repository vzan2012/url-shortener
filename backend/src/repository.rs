use crate::base62;
use crate::models::UrlRow;
use sqlx::SqlitePool;

pub async fn init(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query("CREATE TABLE IF NOT EXISTS urls (id INTEGER PRIMARY KEY AUTOINCREMENT, original_url TEXT NOT NULL, short_code TEXT UNIQUE, created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP)",
    ).execute(pool).await?;
    Ok(())
}

pub async fn create_short_url(
    pool: &SqlitePool,
    original_url: &str,
) -> Result<String, sqlx::Error> {
    let mut tx = pool.begin().await?;

    let id = sqlx::query("INSERT INTO urls (original_url) VALUES (?)")
        .bind(original_url)
        .execute(&mut *tx)
        .await?
        .last_insert_rowid();

    let code = base62::encode(id as u64);

    sqlx::query("UPDATE urls SET short_code = ? WHERE id = ?")
        .bind(&code)
        .bind(id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;
    Ok(code)
}

pub async fn find_original_url(
    pool: &SqlitePool,
    code: &str,
) -> Result<Option<String>, sqlx::Error> {
    let row = sqlx::query_as::<_, UrlRow>("SELECT original_url FROM urls WHERE short_code = ?")
        .bind(code)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(|r| r.original_url))
}
