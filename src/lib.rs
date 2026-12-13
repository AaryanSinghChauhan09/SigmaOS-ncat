// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::{
    io::{self, AsyncWriteExt},
    net::{TcpListener, TcpStream, UdpSocket},
};
use tracing::info;

/// Configuration for all ncat operations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NcatConfig {
    pub host: String,
    pub port: u16,
    pub udp: bool,
    pub tls: bool,
    pub tls_insecure: bool,
    /// Timeout in milliseconds; 0 means no timeout.
    pub timeout_ms: u64,
}

impl Default for NcatConfig {
    fn default() -> Self {
        Self {
            host: "0.0.0.0".to_string(),
            port: 0,
            udp: false,
            tls: false,
            tls_insecure: false,
            timeout_ms: 0,
        }
    }
}

/// Errors that ncat operations can return.
#[derive(Debug, Error)]
pub enum NcatError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("bind failed: {0}")]
    Bind(std::io::Error),

    #[error("connect failed: {0}")]
    Connect(std::io::Error),

    #[error("file not found: {0}")]
    FileNotFound(PathBuf),

    #[error("TLS error: {0}")]
    Tls(String),
}

// ─── TLS helpers ────────────────────────────────────────────────────────────

#[cfg(feature = "tls")]
mod tls_impl {
    use super::*;
    use rustls::ClientConfig;
    use std::sync::Arc;
    use tokio_rustls::TlsConnector;
    use tracing::warn;

    #[derive(Debug)]
    struct NoVerifier;

    impl rustls::client::danger::ServerCertVerifier for NoVerifier {
        fn verify_server_cert(
            &self,
            _end_entity: &rustls::pki_types::CertificateDer<'_>,
            _intermediates: &[rustls::pki_types::CertificateDer<'_>],
            _server_name: &rustls::pki_types::ServerName<'_>,
            _ocsp_response: &[u8],
            _now: rustls::pki_types::UnixTime,
        ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
            Ok(rustls::client::danger::ServerCertVerified::assertion())
        }

        fn verify_tls12_signature(
            &self,
            _message: &[u8],
            _cert: &rustls::pki_types::CertificateDer<'_>,
            _dss: &rustls::DigitallySignedStruct,
        ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
            Ok(rustls::client::danger::HandshakeSignatureValid::assertion())
        }

        fn verify_tls13_signature(
            &self,
            _message: &[u8],
            _cert: &rustls::pki_types::CertificateDer<'_>,
            _dss: &rustls::DigitallySignedStruct,
        ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
            Ok(rustls::client::danger::HandshakeSignatureValid::assertion())
        }

        fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
            #[allow(deprecated)]
            rustls::crypto::ring::default_provider()
                .signature_verification_algorithms
                .supported_schemes()
        }
    }

    pub async fn wrap_tls(
        stream: TcpStream,
        host: &str,
        insecure: bool,
    ) -> Result<tokio_rustls::client::TlsStream<TcpStream>, NcatError> {
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let config = if insecure {
            warn!("TLS certificate verification disabled (--tls-insecure)");
            ClientConfig::builder_with_provider(provider)
                .with_safe_default_protocol_versions()
                .map_err(|e| NcatError::Tls(e.to_string()))?
                .dangerous()
                .with_custom_certificate_verifier(Arc::new(NoVerifier))
                .with_no_client_auth()
        } else {
            let certs = rustls_native_certs::load_native_certs();
            let mut roots = rustls::RootCertStore::empty();
            for cert in certs.certs {
                roots.add(cert).map_err(|e| NcatError::Tls(e.to_string()))?;
            }
            ClientConfig::builder_with_provider(provider)
                .with_safe_default_protocol_versions()
                .map_err(|e| NcatError::Tls(e.to_string()))?
                .with_root_certificates(roots)
                .with_no_client_auth()
        };

        let connector = TlsConnector::from(Arc::new(config));
        let server_name = rustls::pki_types::ServerName::try_from(host.to_string())
            .map_err(|e| NcatError::Tls(e.to_string()))?;
        connector
            .connect(server_name, stream)
            .await
            .map_err(|e| NcatError::Tls(e.to_string()))
    }
}

// ─── TCP helpers ─────────────────────────────────────────────────────────────

async fn tcp_bidirectional(stream: TcpStream) -> Result<(), NcatError> {
    let (mut reader, mut writer) = stream.into_split();
    let mut stdin = io::stdin();
    let mut stdout = io::stdout();

    tokio::select! {
        result = io::copy(&mut reader, &mut stdout) => {
            result?;
        }
        result = io::copy(&mut stdin, &mut writer) => {
            result?;
        }
    }
    Ok(())
}

// ─── Public async API ────────────────────────────────────────────────────────

/// Bind a TCP (or UDP) listener, accept one connection, and bridge it to
/// stdin/stdout bidirectionally.
pub async fn listen(cfg: &NcatConfig) -> Result<(), NcatError> {
    if cfg.udp {
        return listen_udp(cfg).await;
    }

    let addr = format!("{}:{}", cfg.host, cfg.port);
    let listener = TcpListener::bind(&addr).await.map_err(NcatError::Bind)?;
    let local = listener.local_addr()?;
    info!(addr = %local, "listening");

    let (stream, peer) = listener.accept().await?;
    info!(peer = %peer, "accepted");

    tcp_bidirectional(stream).await
}

async fn listen_udp(cfg: &NcatConfig) -> Result<(), NcatError> {
    let addr = format!("{}:{}", cfg.host, cfg.port);
    let sock = UdpSocket::bind(&addr).await.map_err(NcatError::Bind)?;
    let local = sock.local_addr()?;
    info!(addr = %local, "UDP listening");

    let mut buf = vec![0u8; 65535];
    let (n, peer) = sock.recv_from(&mut buf).await?;
    info!(peer = %peer, bytes = n, "UDP received");
    let mut stdout = io::stdout();
    stdout.write_all(&buf[..n]).await?;
    stdout.flush().await?;
    Ok(())
}

/// Connect to `cfg.host:cfg.port` over TCP (or UDP) and bridge to stdin/stdout.
pub async fn connect(cfg: &NcatConfig) -> Result<(), NcatError> {
    if cfg.udp {
        return connect_udp(cfg).await;
    }

    let addr = format!("{}:{}", cfg.host, cfg.port);
    let stream = TcpStream::connect(&addr)
        .await
        .map_err(NcatError::Connect)?;
    info!(addr = %addr, "connected");

    #[cfg(feature = "tls")]
    if cfg.tls {
        let tls_stream = tls_impl::wrap_tls(stream, &cfg.host, cfg.tls_insecure).await?;
        let (mut reader, mut writer) = io::split(tls_stream);
        let mut stdin = io::stdin();
        let mut stdout = io::stdout();
        tokio::select! {
            result = io::copy(&mut reader, &mut stdout) => { result?; }
            result = io::copy(&mut stdin, &mut writer) => { result?; }
        }
        return Ok(());
    }

    tcp_bidirectional(stream).await
}

async fn connect_udp(cfg: &NcatConfig) -> Result<(), NcatError> {
    let remote = format!("{}:{}", cfg.host, cfg.port);
    let sock = UdpSocket::bind("0.0.0.0:0").await?;
    sock.connect(&remote).await.map_err(NcatError::Connect)?;
    info!(addr = %remote, "UDP connected");

    let mut stdin_buf = Vec::new();
    let mut stdin = io::stdin();
    io::copy(&mut stdin, &mut stdin_buf).await?;
    sock.send(&stdin_buf).await?;
    Ok(())
}

/// Connect to `cfg.host:cfg.port` and copy the contents of `path` over the
/// socket. Returns the number of bytes transferred.
pub async fn send_file(cfg: &NcatConfig, path: &Path) -> Result<u64, NcatError> {
    if !path.exists() {
        return Err(NcatError::FileNotFound(path.to_path_buf()));
    }

    let addr = format!("{}:{}", cfg.host, cfg.port);
    let stream = TcpStream::connect(&addr)
        .await
        .map_err(NcatError::Connect)?;
    info!(addr = %addr, file = %path.display(), "sending file");

    let mut file = tokio::fs::File::open(path).await?;
    let (_, mut writer) = stream.into_split();
    let n = io::copy(&mut file, &mut writer).await?;
    info!(bytes = n, "file sent");
    Ok(n)
}

/// Bind a TCP listener, accept one connection, and copy the socket to `path`
/// (or stdout if `path` is `None`). Returns the number of bytes transferred.
pub async fn receive_file(cfg: &NcatConfig, path: Option<&Path>) -> Result<u64, NcatError> {
    let addr = format!("{}:{}", cfg.host, cfg.port);
    let listener = TcpListener::bind(&addr).await.map_err(NcatError::Bind)?;
    let local = listener.local_addr()?;
    info!(addr = %local, "waiting for file");

    let (stream, peer) = listener.accept().await?;
    info!(peer = %peer, "accepted for file receive");

    let (mut reader, _) = stream.into_split();

    let n = match path {
        Some(p) => {
            let mut file = tokio::fs::File::create(p).await?;
            io::copy(&mut reader, &mut file).await?
        }
        None => {
            let mut stdout = io::stdout();
            io::copy(&mut reader, &mut stdout).await?
        }
    };

    info!(bytes = n, "file received");
    Ok(n)
}

// ─── Unit tests ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_default_values() {
        let cfg = NcatConfig::default();
        assert_eq!(cfg.host, "0.0.0.0");
        assert_eq!(cfg.port, 0);
        assert!(!cfg.udp);
        assert!(!cfg.tls);
        assert!(!cfg.tls_insecure);
        assert_eq!(cfg.timeout_ms, 0);
    }

    #[test]
    fn error_display_non_empty() {
        let variants: Vec<NcatError> = vec![
            NcatError::Io(std::io::Error::other("test io")),
            NcatError::Bind(std::io::Error::other("test bind")),
            NcatError::Connect(std::io::Error::other("test connect")),
            NcatError::FileNotFound(PathBuf::from("/not/there")),
            NcatError::Tls("bad cert".to_string()),
        ];
        for e in variants {
            assert!(!e.to_string().is_empty(), "Display empty for {e:?}");
        }
    }
}
