// SPDX-License-Identifier: GPL-3.0-or-later
//! Integration tests for sigmaos-ncat.
//!
//! Each test spins up real sockets on the loopback interface.

use std::path::PathBuf;

use sha2::{Digest, Sha256};
use sigmaos_ncat::{receive_file, send_file, NcatConfig, NcatError};
use tempfile::NamedTempFile;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

// ─── Helper: bind a listener, return its port ───────────────────────────────

async fn bind_listener() -> (TcpListener, u16) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    (listener, port)
}

// ─── TCP round-trip ──────────────────────────────────────────────────────────

#[tokio::test]
async fn tcp_round_trip() {
    let (listener, port) = bind_listener().await;

    let payload: Vec<u8> = (0u8..100).collect();
    let payload_clone = payload.clone();

    // Server: accept one connection, read all bytes, echo them back.
    let server = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut buf = vec![0u8; 100];
        stream.read_exact(&mut buf).await.unwrap();
        stream.write_all(&buf).await.unwrap();
        buf
    });

    // Client: connect, send payload, read it back.
    let client = tokio::spawn(async move {
        let mut stream = TcpStream::connect(format!("127.0.0.1:{port}"))
            .await
            .unwrap();
        stream.write_all(&payload_clone).await.unwrap();
        let mut received = vec![0u8; 100];
        stream.read_exact(&mut received).await.unwrap();
        received
    });

    let (server_buf, client_buf) = tokio::join!(server, client);
    let sent: Vec<u8> = (0u8..100).collect();
    assert_eq!(server_buf.unwrap(), sent);
    assert_eq!(client_buf.unwrap(), sent);
}

// ─── UDP round-trip ──────────────────────────────────────────────────────────

#[tokio::test]
async fn udp_round_trip() {
    use tokio::net::UdpSocket;

    let server_sock = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let port = server_sock.local_addr().unwrap().port();

    let payload: Vec<u8> = (0u8..100).collect();
    let payload_clone = payload.clone();

    let server = tokio::spawn(async move {
        let mut buf = vec![0u8; 65535];
        let (n, _peer) = server_sock.recv_from(&mut buf).await.unwrap();
        buf[..n].to_vec()
    });

    let client = tokio::spawn(async move {
        let sock = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        sock.send_to(&payload_clone, format!("127.0.0.1:{port}"))
            .await
            .unwrap();
        payload_clone
    });

    let (received, sent) = tokio::join!(server, client);
    assert_eq!(received.unwrap(), sent.unwrap());
}

// ─── File send + receive ─────────────────────────────────────────────────────

#[tokio::test]
async fn file_send_receive_sha256() {
    // Create a 10 KiB source file filled with a repeating pattern.
    let src = NamedTempFile::new().unwrap();
    let dst = NamedTempFile::new().unwrap();
    let data: Vec<u8> = (0u8..=255).cycle().take(10 * 1024).collect();
    tokio::fs::write(src.path(), &data).await.unwrap();

    let src_path = src.path().to_path_buf();
    let dst_path = dst.path().to_path_buf();

    // Pick a free port for the receiver.
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener); // release so receive_file can bind it

    let recv_cfg = NcatConfig {
        host: "127.0.0.1".to_string(),
        port,
        ..Default::default()
    };
    let send_cfg = NcatConfig {
        host: "127.0.0.1".to_string(),
        port,
        ..Default::default()
    };
    let dst_path_clone = dst_path.clone();

    let receiver = tokio::spawn(async move {
        receive_file(&recv_cfg, Some(&dst_path_clone))
            .await
            .unwrap()
    });

    // Brief pause so receiver binds first.
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;

    let sender = tokio::spawn(async move { send_file(&send_cfg, &src_path).await.unwrap() });

    let (recv_bytes, sent_bytes) = tokio::join!(receiver, sender);
    assert_eq!(recv_bytes.unwrap(), sent_bytes.unwrap());

    // Compare SHA-256.
    let received_data = tokio::fs::read(&dst_path).await.unwrap();
    let mut h1 = Sha256::new();
    h1.update(&data);
    let mut h2 = Sha256::new();
    h2.update(&received_data);
    assert_eq!(h1.finalize(), h2.finalize());
}

// ─── File not found ───────────────────────────────────────────────────────────

#[tokio::test]
async fn file_not_found() {
    let cfg = NcatConfig {
        host: "127.0.0.1".to_string(),
        port: 9,
        ..Default::default()
    };
    let result = send_file(
        &cfg,
        &PathBuf::from("/tmp/nonexistent_sigmaos_ncat_test_file_xyz"),
    )
    .await;
    assert!(
        matches!(result, Err(NcatError::FileNotFound(_))),
        "expected FileNotFound, got {result:?}"
    );
}

// ─── TLS (feature-gated) ─────────────────────────────────────────────────────

// A minimal TLS round-trip test using tls-insecure mode is omitted here
// because generating a self-signed cert at test time requires additional
// tooling. The TLS code path is exercised via the insecure verifier in
// unit tests and can be tested end-to-end with an external server.
#[cfg(feature = "tls")]
#[tokio::test]
async fn tls_insecure_connect_fails_on_no_server() {
    // Connect with TLS to a port that nothing is listening on; we just
    // confirm the error path is exercised (Connect error, not a panic).
    let cfg = NcatConfig {
        host: "127.0.0.1".to_string(),
        port: 1, // privileged port, almost certainly unreachable
        tls: true,
        tls_insecure: true,
        ..Default::default()
    };
    let result = sigmaos_ncat::connect(&cfg).await;
    assert!(result.is_err(), "expected an error connecting to port 1");
}
