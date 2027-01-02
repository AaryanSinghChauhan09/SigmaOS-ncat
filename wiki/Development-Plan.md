# SigmaOS-ncat — Development Plan

> **Last Updated:** 2027-01-02 · **Domain:** Networking, IPC & Protocols · **Maturity:** `Beta`

## 1. Current State & Contract

- **Description:** ncat listener/client helper for TCP/UDP, file transfer, TLS
- **Language / Scope:** `Rust` (2 source files, 467 non-empty LOC, 3 test files)
- **Provides:** `netcat`
- **Depends On:** None declared
- **Test Evidence:** cargo test -- all unit, integration, and property-based tests pass

## 2. Open-Source OS Parity Benchmarks

External distributions are referenced strictly as engineering benchmarks; shipped `SigmaOS-ncat` code and docs remain 100% SigmaOS-branded (`GPL-3.0-or-later`).

- **Fleet Domain Benchmarks:** NetworkManager, systemd-networkd, iproute2, OpenBSD pf, WireGuard, Redox scheme IPC, D-Bus.
- **Debian / Stable Baseline:** Debian `NetworkManager` / `systemd-networkd` / `iproute2` / `nftables` clean separation
- **Cross-Distro Inspiration:** Linux Mint zero-config Wi-Fi/Bluetooth tray UX and Kali unprivileged/bounded packet-capture & network-audit diagnostics
- **Domain Engineering Rule:** Bound timeouts and buffers; validate IPv4/IPv6/URLs strictly and redact credentials from logs.

## 3. Phased Development Roadmap

### Phase 1 — Active Milestone
- Maintain test parity and close open OS parity gaps

### Phase 2 — Open-Source OS Parity & Hardening
- Cover protocol/config parsing and timeout/malformed-packet failure paths with offline unit tests.
- Verify `--json` status output and deterministic exit codes.
- Document swappable network/firewall backend contracts.

### Phase 3 — Fleet Integration & Release Readiness
- Keep `COMPONENT.toml` (`provides`/`depends_on`) and `tools-sigmaos.sh` synced with `SigmaOS/COMPONENTS.toml`.
- Maintain AAA + FIRST unit and `tests/` CLI integration tests (including deterministic failure-path tests).
- Sync `STATUS.md`, `CHANGELOG.md`, and `wiki/` to `origin/main` and `<repo>.wiki.git`.

## 4. Verification Gate

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## 5. See Also

- [Home](Home.md)
- [README](../README.md) · [STATUS](../STATUS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [Future Plan: Linux & BSD Parity](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Future-Plan-Linux-and-BSD-Parity)
- [Competitor Parity & Gap Matrix](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Competitor-Parity-And-Gap-Matrix)
