FROM rust:alpine3.25 as builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-20261218-slim
COPY --from=builder /app/target/release/url-shortener /usr/local/bin/url-shortener
ENV BIND_ADDR=0.0.0.0:8080
CMD ["url-shortener"]
