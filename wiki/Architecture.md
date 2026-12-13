# Architecture

## Crate layout

```
sigmaos-ncat/
├── src/
│   ├── lib.rs      — public async API and types
│   └── main.rs     — CLI entry point
└── tests/
    ├── integration.rs  — TCP/UDP/file round-trip tests
    └── prop_tests.rs   — proptest property-based tests
```

## Public API (`sigmaos_ncat` crate)

### `NcatConfig`

Serialisable configuration struct (serde). Fields:

| Field          | Type     | Default      | Description                              |
|---------------|----------|--------------|------------------------------------------|
| `host`        | `String` | `"0.0.0.0"` | Bind or connect address                  |
| `port`        | `u16`    | `0`          | Port (0 = OS assigns)                    |
| `udp`         | `bool`   | `false`      | Use UDP instead of TCP                   |
| `tls`         | `bool`   | `false`      | Wrap TCP with TLS (feature `tls`)        |
| `tls_insecure`| `bool`   | `false`      | Skip cert verification (`warn!` emitted) |
| `timeout_ms`  | `u64`    | `0`          | Timeout in ms; 0 = no timeout            |

### `NcatError`

`thiserror`-derived enum:

- `Io(std::io::Error)` — general I/O failure
- `Bind(std::io::Error)` — listener bind failed
- `Connect(std::io::Error)` — outbound connect failed
- `FileNotFound(PathBuf)` — source file missing before dial
- `Tls(String)` — TLS handshake or configuration error

### Async functions

| Function        | Description                                              |
|----------------|----------------------------------------------------------|
| `listen`        | Bind TCP/UDP, accept one peer, bridge to stdin/stdout    |
| `connect`       | Connect TCP/UDP, bridge to stdin/stdout (TLS optional)   |
| `send_file`     | Connect TCP, stream file contents to remote              |
| `receive_file`  | Bind TCP, receive incoming bytes to file or stdout       |

## Data flow

```
listen():
  TcpListener::bind → accept() → tokio::select! {
      copy(socket_read → stdout)
      copy(stdin → socket_write)
  }

connect():
  TcpStream::connect → [TLS wrap] → tokio::select! { … }

send_file():
  path.exists? → TcpStream::connect → tokio::io::copy(file → socket)

receive_file():
  TcpListener::bind → accept() → tokio::io::copy(socket → file|stdout)
```

## TLS

Feature-gated behind `tls` (default). Uses `tokio-rustls` with `rustls` and
the system trust store (`rustls-native-certs`). `tls_insecure` installs a
no-op `ServerCertVerifier`; a `warn!` is emitted before the handshake.
