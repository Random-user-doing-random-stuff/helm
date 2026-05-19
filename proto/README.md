# `proto/` — gRPC contracts

Single source of truth. Generated Rust lives in `crates/helm-proto/src/gen/`; generated TS in `packages/helm-sdk-ts/src/gen/`.

## Generate

```bash
just proto-gen
```

Requires [`buf`](https://buf.build/docs/installation) on PATH.

## Versioning

API version is encoded in the package path (`helm.v1`). Breaking changes go in a `helm.v2` package, not by editing existing messages.
