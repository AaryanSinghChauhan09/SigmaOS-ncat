// SPDX-License-Identifier: GPL-3.0-or-later
//! Property-based tests for sigmaos-ncat.

use proptest::prelude::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

// P1 — TCP round-trip preserves payload.
//
// Generate payloads up to 64 KiB; send via a loopback listen+connect pair;
// assert received == sent. Runs 64 iterations (network tests are slower).
proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn tcp_round_trip_preserves_payload(payload in prop::collection::vec(any::<u8>(), 0..=65536)) {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();

        rt.block_on(async {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let port = listener.local_addr().unwrap().port();
            let payload_len = payload.len();
            let payload_send = payload.clone();

            let server = tokio::spawn(async move {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut received = Vec::with_capacity(payload_len);
                // Read until the client shuts down the write half.
                stream.read_to_end(&mut received).await.unwrap();
                received
            });

            let client = tokio::spawn(async move {
                let mut stream = TcpStream::connect(format!("127.0.0.1:{port}"))
                    .await
                    .unwrap();
                stream.write_all(&payload_send).await.unwrap();
                // Shut down the write half so the server's read_to_end completes.
                stream.shutdown().await.unwrap();
            });

            client.await.unwrap();
            let received = server.await.unwrap();
            prop_assert_eq!(received, payload);
            Ok(())
        }).unwrap();
    }
}
