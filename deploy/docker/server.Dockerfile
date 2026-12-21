# syntax=docker/dockerfile:1.7

FROM rust:1.100-bookworm AS builder
WORKDIR /build

# Cache deps first.
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY crates ./crates
COPY proto ./proto

RUN apt-get update && apt-get install -y --no-install-recommends \
    protobuf-compiler libssl-dev pkg-config \
    && rm -rf /var/lib/apt/lists/*

RUN cargo build --release -p helm-server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates libssl3 \
    && rm -rf /var/lib/apt/lists/* \
    && useradd -m -u 10001 helm

COPY --from=builder /build/target/release/helm-server /usr/local/bin/helm-server

USER helm
WORKDIR /var/lib/helm
EXPOSE 8080 50051

ENTRYPOINT ["/usr/local/bin/helm-server"]
