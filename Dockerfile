FROM lukemathwalker/cargo-chef:latest-rust-1.100.1-trixie AS chef
WORKDIR app

FROM chef AS planner

COPY Cargo.toml Cargo.toml
COPY Cargo.lock Cargo.lock

RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder

COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json

COPY Cargo.toml Cargo.toml
COPY Cargo.lock Cargo.lock
COPY src src

RUN cargo build --release

FROM gcr.io/distroless/cc-debian13 AS runtime

COPY --from=builder /app/target/release/checkpoint /app/target/release/checkpoint-controller /app/target/release/checkpoint-webhook /app/target/release/checkpoint-checker /usr/local/bin/
