# URL Shortener

This API project is written in Rust with actix-web, SQLite, and Docker.
Built while working through the "Design a URL Shortener" chapter of _System Design Interview_.

## API Features

- `GET /{code}` redirects to the original URL (HTTP 302)
- `POST /shorten` creates a short code for an http/https URL
- Base-62 short codes generated from the database row ID, so there are no collisions
- URL validation (http/https only, max 2048 characters)
- Create and update run in a single database transaction
- One custom error type that maps to proper HTTP status codes

## Tech stack

Rust, actix-web, sqlx (SQLite), serde, thiserror, Docker

## Architecture

```mermaid
flowchart LR
    U[Browser] -->|loads page| F["nginx :3000<br/>index.html + app.js"]
    U -->|"POST /shorten, GET /code"| A["actix-web API :8080"]

    subgraph Backend
        A --> H[handlers]
        H --> S["services<br/>URL validation"]
        H --> C[("In-memory cache")]
        H --> R[repository]
        R --> D[("SQLite<br/>Docker volume")]
    end
```

## Redirect flow

```mermaid
sequenceDiagram
    participant B as Browser
    participant A as API
    participant C as Cache
    participant D as SQLite

    B->>A: GET /abc
    A->>C: get("abc")
    alt cache hit
        C-->>A: original URL
    else cache miss
        A->>D: SELECT original_url
        D-->>A: original URL
        A->>C: insert("abc", url)
    end
    A-->>B: 302 Location: original URL
```

## Run with Docker

```bash
docker compose up --build -d
```

The API is available at http://127.0.0.1:8080. Data is kept in a Docker volume.

## Run locally

```bash
cd backend
cargo run
```

Settings (optional environment variables): `DATABASE_URL`, `BIND_ADDR`.

## API

Create a short URL:

```bash
curl -X POST http://127.0.0.1:8080/shorten \
  -H "Content-Type: application/json" \
  -d '{"url":"https://example.com"}'
# {"short_code":"1","original_url":"https://example.com"}
```

Follow it:

```bash
curl -i http://127.0.0.1:8080/1
# HTTP/1.1 302 Found
# location: https://example.com
```

| Status | Meaning                       |
| ------ | ----------------------------- |
| 200    | Short URL created             |
| 302    | Redirect to the original URL  |
| 400    | Invalid URL or malformed JSON |
| 404    | Unknown short code            |
| 500    | Database error                |

## Project structure

```
backend/src/
  main.rs         start the server
  handlers.rs     HTTP layer
  services.rs     URL validation
  repository.rs   all SQL
  models.rs       request/response structs
  error.rs        custom error type
  base62.rs       ID to short code
  cache.rs        in-memory cache
```

## Design notes

- **302 vs 301:** 302 is used so every click reaches the server (useful for analytics later). 301 would be cached by browsers.
- **Capacity:** 7 base-62 characters give about 3.5 trillion codes (62^7).
- **Single server:** IDs come from the database. A multi-server setup would need a distributed ID generator (for example Snowflake).
- **Cache:** Redirects check an in-memory `HashMap` before the database. The cache has no limit or expiry. A production version would use LRU(Least Recently Used) cache or Redis.

## Contributing

Contributions are welcome.

1. Fork the repo and create a branch: `git checkout -b my-change`
2. Make your change, then run `cargo fmt` and `cargo test`
3. Open a pull request describing what you changed and why

**Ideas:** click counts, link expiry, rate limiting, an LRU cache.

## Author

**Deepak Guptha Sitharaman**: full-stack developer with a UI/UX design background and a Master's in Human-Computer Interaction Design.

- LinkedIn: [Deepak Guptha Sitharaman](https://www.linkedin.com/in/deepak-guptha-sitharaman-b31a12142/)
