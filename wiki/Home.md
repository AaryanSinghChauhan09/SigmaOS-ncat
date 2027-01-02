# SigmaOS-ncat

ncat listener/client helper for TCP/UDP, file transfer, TLS

**Status:** Beta · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `netcat`
- **Depends on:** none declared
- **Test evidence:** `cargo test -- all unit, integration, and property-based tests pass`

## Overview

Async TCP/UDP listener, client, and file-transfer tool for the SigmaOS component fleet. Built on [tokio](https://tokio.rs/) with optional TLS via [rustls](https://github.com/rustls/rustls).

## Quick start

```sh
cargo build --release
alias ncat="./target/release/sigmaos-ncat"
```

### Listen (TCP)

```sh
ncat listen --host 0.0.0.0 --port 4444
```

### Connect (TCP)

```sh
ncat connect 127.0.0.1 4444
```

### Send a file

```sh
# Terminal 1 — receiver
ncat receive --port 5555 --out /tmp/received.bin

# Terminal 2 — sender
ncat send 127.0.0.1 5555 /path/to/file.bin
```

Output:
```
sent 10240 bytes
received 10240 bytes
```

### UDP mode

```sh
ncat listen --port 4444 --udp
ncat connect 127.0.0.1 4444 --udp
```

### TLS

Connect with TLS certificate verification (uses system trust store):

```sh
ncat connect example.com 443 --tls
```

Skip verification (for testing only — never use in production):

```sh
ncat connect 127.0.0.1 8443 --tls --tls-insecure
```

> **Note:** TLS support requires the `tls` feature (enabled by default). Build without it via `cargo build --no-default-features`.

## Log level

Set `SIGMAOS_LOG` to control tracing output:

```sh
SIGMAOS_LOG=debug ncat listen --port 4444
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — SigmaOS system image builder
- [Wiki](wiki/Home.md) — Architecture, development guide, and changelog

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-ncat)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
