# Pinned stable toolchain: a floating one can stop compiling a dependency overnight.
FROM rust:1.99-alpine AS chef

RUN apk add --no-cache bash curl libc-dev clang openssl-dev openssl-libs-static pkgconfig
RUN cargo install cargo-chef --locked --version 0.1.78 && \
    cargo install topcoat-cli --locked --version 0.12.1

WORKDIR /work

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# Dependencies build in their own layer, so a code-only change reuses it from the build cache.
FROM chef AS builder
COPY --from=planner /work/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN topcoat asset bundle --release

# The runtime keeps the Rust toolchain: visitors' code is built with cargo inside the container.
FROM rust:1.99-alpine AS runner

RUN rustup component add rustfmt

WORKDIR /app

COPY --from=builder /work/target/release/tryrust /app/tryrust
COPY --from=builder /work/target/release/assets /app/assets
COPY --from=builder /work/public /app/public

ENV RUST_LOG="info"
ENV HOST="0.0.0.0"
ENV PORT="8080"
ENV TOKIO_WORKER_THREADS="2"

EXPOSE 8080
ENTRYPOINT ["/app/tryrust"]
