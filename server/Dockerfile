# syntax=docker/dockerfile:1.7
# API image: cargo-chef for cached dependency builds, distroless runtime, non-root.
FROM rust:1-bookworm AS chef
RUN apt-get update && apt-get install -y --no-install-recommends nasm && rm -rf /var/lib/apt/lists/* \
 && cargo install cargo-chef --locked
WORKDIR /src

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /src/recipe.json recipe.json
RUN cargo chef cook --release -p api --features api/s3,api/asm --recipe-path recipe.json
COPY . .
RUN cargo build --release -p api --features api/s3,api/asm \
 && cargo build --release -p db --bin seed \
 && strip target/release/api target/release/seed

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=builder /src/target/release/api /usr/local/bin/api
COPY --from=builder /src/target/release/seed /usr/local/bin/seed
ENV BIND_ADDR=0.0.0.0:8080 MEDIA_ROOT=/var/media RUST_LOG=info,sqlx=warn
EXPOSE 8080
USER nonroot
# Migrations run at startup (sqlx takes a Postgres advisory lock, so replicas don't race).
ENTRYPOINT ["/usr/local/bin/api"]
