# ---- build ----
FROM rust:1-bookworm AS builder
WORKDIR /app

# Cache dependencies: build a dummy binary with the real manifest first.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs \
    && cargo build --release --locked \
    && rm -rf src target/release/deps/mathclass_api* target/release/mathclass-api*

COPY migrations ./migrations
COPY src ./src
RUN touch src/main.rs && cargo build --release --locked

# ---- runtime ----
FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/mathclass-api /usr/local/bin/mathclass-api
# Runs as whatever uid compose sets (1000); a matching default user for plain `docker run`.
RUN useradd --uid 1000 --no-create-home --shell /usr/sbin/nologin app
USER 1000:1000
ENV BIND_ADDR=0.0.0.0:8080 RUST_LOG=info
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=3s --start-period=20s \
    CMD curl -fsS http://127.0.0.1:8080/api/health || exit 1
CMD ["mathclass-api"]
