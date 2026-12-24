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

RUN apt-get update \
    && apt-get install -y \
      time

COPY --from=builder /app/target/release/y2j /usr/local/bin/y2j

CMD ["/usr/local/bin/y2j"]
