use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct ShortenRequest {
    pub url: String,
}

#[derive(Serialize)]
pub struct ShortenResponse {
    pub short_code: String,
    pub original_url: String,
}

#[derive(sqlx::FromRow)]
pub struct UrlRow {
    pub original_url: String,
}
