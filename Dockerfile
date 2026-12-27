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

RUN rustup target add "$(uname -m)-unknown-linux-musl"

CMD ["sh", "-c", "\
    MUSL_TARGET=\"$(uname -m)-unknown-linux-musl\" \
    && cargo build \
    && cargo build --release \
    && RUSTFLAGS='-C linker=rust-lld -C link-self-contained=yes' cargo build --release --target \"$MUSL_TARGET\" \
    && mkdir -p target/musl \
    && cp \"target/$MUSL_TARGET/release/y2j\" target/musl/y2j \
"]


FROM base AS packager

RUN CARGO_HOME=/tmp/cargo cargo install --locked --root /usr/local cargo-deb --version 3.8.0 \
    && rm -rf /tmp/cargo

CMD ["cargo", "deb"]


FROM debian:stable-slim AS runner

WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends time \
    && rm -rf /var/lib/apt/lists/*

ENV PATH="/app/target/release:${PATH}"

ENTRYPOINT ["sh", "-c", "exec /usr/bin/time -v $@", "--"]
