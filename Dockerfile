FROM rust:latest AS base

WORKDIR /app

FROM base AS test

RUN rustup component add rustfmt clippy

COPY Cargo.toml Cargo.lock* ./
COPY rustfmt.toml clippy.toml ./
COPY src ./src
COPY tests ./tests
RUN if [ -f Cargo.lock ]; then cargo fetch --locked; else cargo fetch; fi

CMD ["cargo", "test", "--all-features"]

FROM base AS builder

COPY Cargo.toml Cargo.lock* ./
COPY src ./src

RUN cargo build --release

FROM debian:stable-slim AS app

RUN useradd --system --no-create-home --shell /usr/sbin/nologin app

COPY --from=builder /app/target/release/rust-project-template /usr/local/bin/rust-project-template

USER app

ENTRYPOINT ["/usr/local/bin/rust-project-template"]
