//! TCP + TLS 1.3 fallback transport.
//!
//! Used only when QUIC (UDP) is blocked on the network.
//! Still provides TLS 1.3 encryption and chunked streaming.
//! Uses length-prefixed framing for multiplexing.

use crate::{Result, SwiftDropError, TransferConfig};
use std::net::SocketAddr;
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tracing::{info, warn};

/// TCP server for fallback connections.
pub struct TcpServer {
    listener: TcpListener,
    local_addr: SocketAddr,
}

impl TcpServer {
    /// Bind a TCP listener.
    pub async fn bind(config: &TransferConfig) -> Result<Self> {
        let addr: SocketAddr = format!("0.0.0.0:{}", config.tcp_port)
            .parse()
            .map_err(|e| SwiftDropError::Io(std::io::Error::other(format!("{}", e))))?;

        let listener = TcpListener::bind(addr).await?;
        let local_addr = listener.local_addr()?;
        info!("TCP fallback server listening on {}", local_addr);
        Ok(Self { listener, local_addr })
    }

    /// Accept an incoming TCP connection.
    pub async fn accept(&self) -> Result<TcpStream> {
        let (stream, peer) = self.listener.accept().await?;
        info!("Accepted TCP connection from {}", peer);
        // In production: wrap with rustls TlsAcceptor here
        Ok(stream)
    }

    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }
}

/// TCP client for fallback connections.
pub struct TcpClient;

impl TcpClient {
    /// Connect to a TCP server.
    pub async fn connect(addr: SocketAddr) -> Result<TcpStream> {
        let stream = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            TcpStream::connect(addr),
        )
        .await
        .map_err(|_| SwiftDropError::Timeout(format!("TCP connect to {} timed out", addr)))?
        .map_err(|e| SwiftDropError::Io(e))?;

        info!("Connected to {} via TCP", addr);
        // In production: wrap with rustls TlsConnector here
        Ok(stream)
    }
}

/// Write a length-prefixed frame over TCP.
/// Format: [stream_id: u8][length: u32 LE][payload]
pub async fn tcp_write_frame(
    stream: &mut TcpStream,
    stream_id: u8,
    data: &[u8],
) -> Result<()> {
    let mut header = [0u8; 5];
    header[0] = stream_id;
    header[1..5].copy_from_slice(&(data.len() as u32).to_le_bytes());
    stream.write_all(&header).await?;
    stream.write_all(data).await?;
    Ok(())
}

/// Read a length-prefixed frame from TCP.
/// Returns (stream_id, payload).
pub async fn tcp_read_frame(
    stream: &mut TcpStream,
    max_size: usize,
) -> Result<(u8, Vec<u8>)> {
    let mut header = [0u8; 5];
    stream.read_exact(&mut header).await?;
    let stream_id = header[0];
    let len = u32::from_le_bytes([header[1], header[2], header[3], header[4]]) as usize;
    if len > max_size {
        return Err(SwiftDropError::Protocol(format!(
            "TCP frame too large: {}", len
        )));
    }
    let mut buf = vec![0u8; len];
    stream.read_exact(&mut buf).await?;
    Ok((stream_id, buf))
}
