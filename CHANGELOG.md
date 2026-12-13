# Changelog

All notable changes to `SigmaOS-ncat` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).
This project uses a rolling-release model: every push to `main` ships.

## [0.2.0] — Replace stub with real TCP/UDP implementation

### Added

- `NcatConfig` struct (serde-serialisable) replaces the bare `State` stub
- `NcatError` enum via `thiserror` with `Io`, `Bind`, `Connect`, `FileNotFound`, `Tls` variants
- `listen()` — async TCP/UDP listener bridged to stdin/stdout
- `connect()` — async TCP/UDP client bridged to stdin/stdout
- `send_file()` — stream a local file over a TCP connection
- `receive_file()` — receive a file from a TCP connection; write to path or stdout
- TLS support (feature-gated `tls`): `--tls`, `--tls-insecure` via `tokio-rustls`
- `src/main.rs` CLI with `listen`, `connect`, `send`, `receive` subcommands
- `SIGMAOS_LOG` env var controls log level via `tracing-subscriber`
- Integration tests: TCP/UDP round-trips, file transfer SHA-256 verification, `FileNotFound` error path
- Property-based tests (proptest, 64 iterations): TCP round-trip preserves arbitrary payloads
- CI workflow: `fmt`, `clippy`, `build`, `test`, `audit` with Cargo cache
- `COMPONENT.toml` updated with `[capabilities]` and `[cross_references]`
- Wiki pages: Home, Architecture, Development, Changelog

### Removed

- Stub `State` struct and its three placeholder tests

## [Unreleased]

_(rolling — changes land on `main` immediately)_

## [0.1.0]

### Added

- Initial SigmaOS component scaffold: ncat listener/client helper for TCP/UDP, file transfer, SSL
