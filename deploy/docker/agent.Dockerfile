# syntax=docker/dockerfile:1.7
# Test image only. Production agents ship as cross-compiled musl binaries.

FROM rust:1.100-bookworm AS builder
WORKDIR /build

COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY crates ./crates
COPY proto ./proto

RUN apt-get update && apt-get install -y --no-install-recommends \
    protobuf-compiler \
    && rm -rf /var/lib/apt/lists/*

RUN cargo build --profile release-agent -p helm-agent

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /build/target/release-agent/helm-agent /usr/local/bin/helm-agent
ENTRYPOINT ["/usr/local/bin/helm-agent"]
