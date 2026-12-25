FROM rust:latest AS base

WORKDIR /app

ENV CARGO_HOME=/app/target/.cargo


FROM base AS tester

ENV RUSTDOCFLAGS="-D warnings"

RUN rustup component add rustfmt clippy

CMD ["sh", "-c", "\
    cargo fmt --all -- --check \
    && cargo clippy --all-targets --all-features -- -D warnings \
    && cargo test --all-targets --all-features \
    && cargo test --doc \
    && cargo doc --no-deps --all-features \
"]


FROM base AS builder

CMD ["sh", "-c", "cargo build && cargo build --release"]


FROM debian:stable-slim AS runner

WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends time \
    && rm -rf /var/lib/apt/lists/*

ENV PATH="/app/target/release:${PATH}"

ENTRYPOINT ["sh", "-c", "exec /usr/bin/time -v $@", "--"]
