# Development Guide

## Prerequisites

- Rust stable toolchain (`rustup install stable`)
- `cargo fmt`, `cargo clippy`, `cargo test` available

## Build

```sh
# Default build (TLS enabled)
cargo build

# Release build
cargo build --release

# Without TLS
cargo build --no-default-features
```

## Test

```sh
# All tests
cargo test

# With logging
SIGMAOS_LOG=debug cargo test -- --nocapture
```

## Lint

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
```

## Logging

Set `SIGMAOS_LOG` to a tracing filter expression:

```sh
SIGMAOS_LOG=info     # info and above
SIGMAOS_LOG=debug    # debug and above
SIGMAOS_LOG=sigmaos_ncat=trace  # only this crate at trace
```

## Contributing

1. Fork and branch from `main`.
2. Run `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` before opening a PR.
3. Keep `CHANGELOG.md` updated under `[Unreleased]`.
4. No unsafe code — `#![forbid(unsafe_code)]` is enforced at the crate root.

## CI

The GitHub Actions workflow (`.github/workflows/ci.yml`) runs on every push and PR to `main`:

- **fmt** — format check
- **clippy** — lint with `-D warnings`
- **build** — release build
- **test** — full test suite
- **audit** — `cargo audit` for advisory vulnerabilities
