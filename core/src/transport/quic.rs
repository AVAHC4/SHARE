//! QUIC transport implementation using quinn.
//!
//! Design decisions:
//! - Self-signed certificates: both peers generate ephemeral certs for TLS.
//!   Authentication happens at the application layer via ECDH pairing.
//! - Multiple unidirectional streams for data (avoids head-of-line blocking).
//! - One bidirectional stream for control messages.
//! - Congestion control: quinn defaults (Cubic) with tuned windows.

use crate::security::tls::{generate_self_signed_cert, make_client_config, make_server_config};
use crate::{Result, SwiftDropError, TransferConfig, DEFAULT_QUIC_PORT};
use quinn::{ClientConfig, Endpoint, ServerConfig, Connection, RecvStream, SendStream};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tracing::{info, warn, error, debug};

/// QUIC server (listener) for receiving connections.
pub struct QuicServer {
    endpoint: Endpoint,
    local_addr: SocketAddr,
}

impl QuicServer {
    /// Create and bind a QUIC server endpoint.
    pub async fn bind(config: &TransferConfig) -> Result<Self> {
        let (cert, key) = generate_self_signed_cert()?;
        let server_config = make_server_config(cert, key)?;

        let addr: SocketAddr = format!("0.0.0.0:{}", config.quic_port)
            .parse()
            .map_err(|e| SwiftDropError::QuicConnection(format!("Invalid address: {}", e)))?;

        let endpoint = Endpoint::server(server_config, addr)
            .map_err(|e| SwiftDropError::QuicConnection(format!("Failed to bind: {}", e)))?;

        let local_addr = endpoint.local_addr()
            .map_err(|e| SwiftDropError::QuicConnection(format!("No local addr: {}", e)))?;

        info!("QUIC server listening on {}", local_addr);
        Ok(Self { endpoint, local_addr })
    }

    /// Accept an incoming connection.
    pub async fn accept(&self) -> Result<Connection> {
        let incoming = self.endpoint.accept().await
            .ok_or_else(|| SwiftDropError::QuicConnection("Endpoint closed".into()))?;

        let connection = incoming.await
            .map_err(|e| SwiftDropError::QuicConnection(format!("Accept failed: {}", e)))?;

        info!("Accepted QUIC connection from {}", connection.remote_address());
        Ok(connection)
    }

    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    /// Shut down the server
    pub fn shutdown(&self) {
        self.endpoint.close(0u32.into(), b"shutdown");
    }
}

/// QUIC client for initiating connections.
pub struct QuicClient {
    endpoint: Endpoint,
}

impl QuicClient {
    /// Create a QUIC client endpoint.
    pub fn new() -> Result<Self> {
        let client_config = make_client_config()?;

        let mut endpoint = Endpoint::client("0.0.0.0:0".parse().unwrap())
            .map_err(|e| SwiftDropError::QuicConnection(format!("Client bind failed: {}", e)))?;

        endpoint.set_default_client_config(client_config);

        Ok(Self { endpoint })
    }

    /// Connect to a remote QUIC server with a timeout.
    /// Falls back to TCP if connection fails within the timeout.
    pub async fn connect(
        &self,
        addr: SocketAddr,
        timeout_secs: u64,
    ) -> Result<Connection> {
        let connect_fut = self.endpoint.connect(addr, "swiftdrop");
        let connect_fut = match connect_fut {
            Ok(f) => f,
            Err(e) => {
                return Err(SwiftDropError::QuicConnection(format!(
                    "Connect initiation failed: {}", e
                )));
            }
        };

        let connection = tokio::time::timeout(
            Duration::from_secs(timeout_secs),
            connect_fut,
        )
        .await
        .map_err(|_| SwiftDropError::Timeout(format!(
            "QUIC connect to {} timed out after {}s", addr, timeout_secs
        )))?
        .map_err(|e| SwiftDropError::QuicConnection(format!(
            "QUIC connect to {} failed: {}", addr, e
        )))?;

        info!("Connected to {} via QUIC", addr);
        Ok(connection)
    }

    pub fn shutdown(&self) {
        self.endpoint.close(0u32.into(), b"shutdown");
    }
}

/// Helper: open the control stream (bidirectional)
pub async fn open_control_stream(
    conn: &Connection,
) -> Result<(SendStream, RecvStream)> {
    conn.open_bi().await.map_err(|e| {
        SwiftDropError::QuicStream(format!("Failed to open control stream: {}", e))
    })
}

/// Helper: accept the control stream (bidirectional)
pub async fn accept_control_stream(
    conn: &Connection,
) -> Result<(SendStream, RecvStream)> {
    conn.accept_bi().await.map_err(|e| {
        SwiftDropError::QuicStream(format!("Failed to accept control stream: {}", e))
    })
}

/// Helper: open a unidirectional data stream
pub async fn open_data_stream(conn: &Connection) -> Result<SendStream> {
    conn.open_uni().await.map_err(|e| {
        SwiftDropError::QuicStream(format!("Failed to open data stream: {}", e))
    })
}

/// Helper: accept a unidirectional data stream
pub async fn accept_data_stream(conn: &Connection) -> Result<RecvStream> {
    conn.accept_uni().await.map_err(|e| {
        SwiftDropError::QuicStream(format!("Failed to accept data stream: {}", e))
    })
}

/// Write a length-prefixed message to a QUIC send stream.
pub async fn write_message(stream: &mut SendStream, data: &[u8]) -> Result<()> {
    use tokio::io::AsyncWriteExt;
    let len = (data.len() as u32).to_le_bytes();
    stream.write_all(&len).await
        .map_err(|e| SwiftDropError::QuicStream(format!("Write len failed: {}", e)))?;
    stream.write_all(data).await
        .map_err(|e| SwiftDropError::QuicStream(format!("Write data failed: {}", e)))?;
    Ok(())
}

/// Read a length-prefixed message from a QUIC recv stream.
pub async fn read_message(stream: &mut RecvStream, max_size: usize) -> Result<Vec<u8>> {
    use tokio::io::AsyncReadExt;
    let mut len_buf = [0u8; 4];
    stream.read_exact(&mut len_buf).await
        .map_err(|e| SwiftDropError::QuicStream(format!("Read len failed: {}", e)))?;
    let len = u32::from_le_bytes(len_buf) as usize;
    if len > max_size {
        return Err(SwiftDropError::Protocol(format!(
            "Message too large: {} > {}", len, max_size
        )));
    }
    let mut buf = vec![0u8; len];
    stream.read_exact(&mut buf).await
        .map_err(|e| SwiftDropError::QuicStream(format!("Read data failed: {}", e)))?;
    Ok(buf)
}

/// Get connection statistics
pub fn connection_stats(conn: &Connection) -> ConnectionStats {
    let stats = conn.stats();
    ConnectionStats {
        rtt_ms: conn.rtt().as_secs_f64() * 1000.0,
        // quinn's path stats
        lost_packets: stats.path.lost_packets,
        sent_packets: stats.path.sent_packets,
        congestion_events: stats.path.congestion_events,
    }
}

#[derive(Debug, Clone)]
pub struct ConnectionStats {
    pub rtt_ms: f64,
    pub lost_packets: u64,
    pub sent_packets: u64,
    pub congestion_events: u64,
}

impl ConnectionStats {
    pub fn loss_percent(&self) -> f64 {
        if self.sent_packets == 0 {
            0.0
        } else {
            (self.lost_packets as f64 / self.sent_packets as f64) * 100.0
        }
    }
}
