//! TLS configuration for QUIC and TCP transports.
//!
//! Both sides use ephemeral self-signed certificates. Actual authentication
//! happens at the application layer via the ECDH pairing protocol—the TLS
//! layer provides transport encryption and forward secrecy.

use crate::{Result, SwiftDropError};
use quinn::{ClientConfig, ServerConfig};
use rcgen::{CertifiedKey, KeyPair};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use std::sync::Arc;

/// Generate a self-signed certificate for QUIC transport.
pub fn generate_self_signed_cert() -> Result<(Vec<CertificateDer<'static>>, PrivateKeyDer<'static>)> {
    let CertifiedKey { cert, key_pair } = rcgen::generate_simple_self_signed(vec![
        "swiftdrop".to_string(),
        "localhost".to_string(),
    ])
    .map_err(|e| SwiftDropError::Tls(format!("Cert generation failed: {}", e)))?;

    let cert_der = CertificateDer::from(cert.der().to_vec());
    let key_der = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key_pair.serialize_der()));

    Ok((vec![cert_der], key_der))
}

/// Create a quinn ServerConfig with our self-signed cert.
pub fn make_server_config(
    certs: Vec<CertificateDer<'static>>,
    key: PrivateKeyDer<'static>,
) -> Result<ServerConfig> {
    let mut server_crypto = rustls::ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .map_err(|e| SwiftDropError::Tls(format!("Server TLS config failed: {}", e)))?;

    // Prefer ChaCha20 on ARM (faster without AES-NI), AES-GCM on x86
    let mut transport_config = quinn::TransportConfig::default();
    transport_config.max_idle_timeout(Some(
        std::time::Duration::from_secs(30).try_into().unwrap(),
    ));
    transport_config.keep_alive_interval(Some(std::time::Duration::from_secs(5)));
    // Generous windows for high-bandwidth local transfers
    transport_config.receive_window(16_777_216u32.into()); // 16 MB
    transport_config.send_window(16_777_216); // 16 MB

    let mut server_config = ServerConfig::with_crypto(Arc::new(
        quinn::crypto::rustls::QuicServerConfig::try_from(server_crypto)
            .map_err(|e| SwiftDropError::Tls(format!("QUIC server crypto failed: {}", e)))?,
    ));
    server_config.transport_config(Arc::new(transport_config));

    Ok(server_config)
}

/// Create a quinn ClientConfig that accepts self-signed certs.
pub fn make_client_config() -> Result<ClientConfig> {
    // We accept any certificate since auth is done at the application layer
    let mut client_crypto = rustls::ClientConfig::builder()
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(SkipServerVerification))
        .with_no_client_auth();

    let mut transport_config = quinn::TransportConfig::default();
    transport_config.max_idle_timeout(Some(
        std::time::Duration::from_secs(30).try_into().unwrap(),
    ));
    transport_config.keep_alive_interval(Some(std::time::Duration::from_secs(5)));
    transport_config.receive_window(16_777_216u32.into());
    transport_config.send_window(16_777_216);

    let mut client_config = ClientConfig::new(Arc::new(
        quinn::crypto::rustls::QuicClientConfig::try_from(client_crypto)
            .map_err(|e| SwiftDropError::Tls(format!("QUIC client crypto failed: {}", e)))?,
    ));
    client_config.transport_config(Arc::new(transport_config));

    Ok(client_config)
}

/// Certificate verifier that skips server verification.
/// Application-layer authentication via ECDH + HMAC handles security.
#[derive(Debug)]
struct SkipServerVerification;

impl rustls::client::danger::ServerCertVerifier for SkipServerVerification {
    fn verify_server_cert(
        &self,
        _end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &rustls::pki_types::ServerName<'_>,
        _ocsp_response: &[u8],
        _now: rustls::pki_types::UnixTime,
    ) -> std::result::Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        Ok(rustls::client::danger::ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &rustls::DigitallySignedStruct,
    ) -> std::result::Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        Ok(rustls::client::danger::HandshakeSignatureValid::assertion())
    }

    fn verify_tls13_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &rustls::DigitallySignedStruct,
    ) -> std::result::Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        Ok(rustls::client::danger::HandshakeSignatureValid::assertion())
    }

    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        vec![
            rustls::SignatureScheme::ECDSA_NISTP256_SHA256,
            rustls::SignatureScheme::ECDSA_NISTP384_SHA384,
            rustls::SignatureScheme::ED25519,
            rustls::SignatureScheme::RSA_PSS_SHA256,
            rustls::SignatureScheme::RSA_PSS_SHA384,
            rustls::SignatureScheme::RSA_PSS_SHA512,
        ]
    }
}
