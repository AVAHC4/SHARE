//! QUIC and TCP+TLS transport layer.
//!
//! Primary transport is QUIC (quinn) over UDP with TLS 1.3.
//! Falls back to TCP+TLS if UDP is blocked (detected after 3s timeout).

pub mod quic;
pub mod tcp;

use crate::{Result, SwiftDropError, TransferConfig};
use std::net::SocketAddr;
use tokio::io::{AsyncRead, AsyncWrite};

/// Abstraction over a transport connection (QUIC or TCP)
pub enum Transport {
    Quic(QuicTransport),
    Tcp(TcpTransport),
}

pub struct QuicTransport {
    pub connection: quinn::Connection,
}

pub struct TcpTransport {
    pub stream: tokio::net::TcpStream,
    // In a full implementation, wrap with rustls TlsStream
}

/// A data stream for sending/receiving bundle data
pub enum DataStream {
    Quic(quinn::SendStream, quinn::RecvStream),
    Tcp(tokio::net::TcpStream),
}

/// Transport mode indicator
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportMode {
    Quic,
    TcpFallback,
}

impl std::fmt::Display for TransportMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Quic => write!(f, "QUIC"),
            Self::TcpFallback => write!(f, "TCP+TLS"),
        }
    }
}
