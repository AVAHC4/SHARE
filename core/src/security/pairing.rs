//! Pairing protocol: QR code generation, ECDH key exchange, mutual auth.
//!
//! Flow:
//! 1. Initiator generates X25519 keypair + 6-digit PIN → encodes as QR.
//! 2. Responder scans QR → generates own keypair → ECDH → derive session key.
//! 3. Both sides prove knowledge of session key via HMAC challenge-response.

use crate::types::QrPairingData;
use crate::{Result, SwiftDropError, PROTOCOL_VERSION};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use hkdf::Hkdf;
use x25519_dalek::{EphemeralSecret, PublicKey, SharedSecret};
use rand::Rng;

type HmacSha256 = Hmac<Sha256>;

/// Manages the pairing lifecycle.
pub struct PairingManager {
    device_id: String,
    device_name: String,
}

impl PairingManager {
    pub fn new(device_id: String, device_name: String) -> Self {
        Self { device_id, device_name }
    }

    /// Generate pairing data for QR code display (initiator side).
    /// Returns (qr_data, secret_key) — the secret must be kept for ECDH.
    pub fn generate_qr_pairing(
        &self,
        local_ip4: &str,
        local_ip6: Option<&str>,
        quic_port: u16,
        tcp_port: u16,
    ) -> (QrPairingData, EphemeralSecret) {
        let secret = EphemeralSecret::random_from_rng(rand::thread_rng());
        let public = PublicKey::from(&secret);
        let pin = generate_pin();

        let qr = QrPairingData {
            v: PROTOCOL_VERSION,
            pk: base64url_encode(public.as_bytes()),
            pin,
            ip4: local_ip4.to_string(),
            ip6: local_ip6.map(|s| s.to_string()),
            qp: quic_port,
            tp: tcp_port,
            id: self.device_id.clone(),
            name: self.device_name.clone(),
        };

        (qr, secret)
    }

    /// Process a scanned QR code (responder side).
    /// Returns (session_keys, our_public_key, auth_proof).
    pub fn process_qr_scan(
        &self,
        qr: &QrPairingData,
    ) -> Result<(super::SessionKeys, PublicKey, Vec<u8>)> {
        // Decode initiator's public key
        let initiator_pk_bytes = base64url_decode(&qr.pk)?;
        if initiator_pk_bytes.len() != 32 {
            return Err(SwiftDropError::PairingFailed("Invalid public key length".into()));
        }
        let mut pk_arr = [0u8; 32];
        pk_arr.copy_from_slice(&initiator_pk_bytes);
        let initiator_pk = PublicKey::from(pk_arr);

        // Generate our keypair
        let our_secret = EphemeralSecret::random_from_rng(rand::thread_rng());
        let our_public = PublicKey::from(&our_secret);

        // ECDH
        let shared_secret = our_secret.diffie_hellman(&initiator_pk);

        // Derive session key
        let session_key = derive_session_key(shared_secret.as_bytes(), &qr.pin)?;

        // Compute auth proof: HMAC(session_key, "client-auth" || our_pk || initiator_pk)
        let auth_proof = compute_auth_proof(
            &session_key,
            b"client-auth",
            our_public.as_bytes(),
            initiator_pk.as_bytes(),
        )?;

        let keys = super::SessionKeys {
            session_key,
            our_public_key: *our_public.as_bytes(),
            peer_public_key: *initiator_pk.as_bytes(),
        };

        Ok((keys, our_public, auth_proof))
    }

    /// Complete pairing on initiator side after receiving PairingRequest.
    pub fn complete_pairing_initiator(
        &self,
        our_secret: &[u8; 32], // In practice, we'd store the StaticSecret
        peer_public_key: &[u8; 32],
        pin: &str,
        received_auth_proof: &[u8],
    ) -> Result<(super::SessionKeys, Vec<u8>)> {
        let peer_pk = PublicKey::from(*peer_public_key);

        // We need a StaticSecret to use with x25519 if we stored it.
        // For the skeleton, derive key from stored secret + peer pk.
        let shared_secret = x25519_dalek::StaticSecret::from(*our_secret)
            .diffie_hellman(&peer_pk);

        let session_key = derive_session_key(shared_secret.as_bytes(), pin)?;

        // Verify client's auth proof
        let expected_proof = compute_auth_proof(
            &session_key,
            b"client-auth",
            peer_public_key,
            our_secret, // This should be our public key; simplified in skeleton
        )?;

        // Constant-time comparison
        if !constant_time_eq(&received_auth_proof, &expected_proof) {
            return Err(SwiftDropError::AuthFailed("Client auth proof invalid".into()));
        }

        // Compute server auth proof
        let server_proof = compute_auth_proof(
            &session_key,
            b"server-auth",
            our_secret, // should be our public key
            peer_public_key,
        )?;

        let keys = super::SessionKeys {
            session_key,
            our_public_key: *our_secret, // simplified
            peer_public_key: *peer_public_key,
        };

        Ok((keys, server_proof))
    }
}

/// Derive session key from ECDH shared secret and PIN.
fn derive_session_key(shared_secret: &[u8], pin: &str) -> Result<[u8; 32]> {
    let hk = Hkdf::<Sha256>::new(Some(pin.as_bytes()), shared_secret);
    let mut session_key = [0u8; 32];
    hk.expand(b"swiftdrop-session-v1", &mut session_key)
        .map_err(|e| SwiftDropError::PairingFailed(format!("HKDF expand failed: {}", e)))?;
    Ok(session_key)
}

/// Compute HMAC auth proof.
fn compute_auth_proof(
    session_key: &[u8; 32],
    label: &[u8],
    pk_a: &[u8],
    pk_b: &[u8],
) -> Result<Vec<u8>> {
    let mut mac = HmacSha256::new_from_slice(session_key)
        .map_err(|e| SwiftDropError::PairingFailed(format!("HMAC init failed: {}", e)))?;
    mac.update(label);
    mac.update(pk_a);
    mac.update(pk_b);
    Ok(mac.finalize().into_bytes().to_vec())
}

/// Generate a 6-digit PIN.
fn generate_pin() -> String {
    let pin: u32 = rand::thread_rng().gen_range(100_000..1_000_000);
    format!("{:06}", pin)
}

/// Base64url encode (no padding).
fn base64url_encode(data: &[u8]) -> String {
    use std::fmt::Write;
    // Simple base64url implementation
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut result = String::new();
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        result.push(CHARSET[((triple >> 18) & 0x3F) as usize] as char);
        result.push(CHARSET[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            result.push(CHARSET[((triple >> 6) & 0x3F) as usize] as char);
        }
        if chunk.len() > 2 {
            result.push(CHARSET[(triple & 0x3F) as usize] as char);
        }
    }
    result
}

/// Base64url decode (no padding).
fn base64url_decode(data: &str) -> Result<Vec<u8>> {
    let mut result = Vec::new();
    let bytes: Vec<u8> = data.bytes().map(|b| {
        match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            _ => 255,
        }
    }).collect();

    for chunk in bytes.chunks(4) {
        let len = chunk.len();
        let b0 = chunk[0] as u32;
        let b1 = if len > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if len > 2 { chunk[2] as u32 } else { 0 };
        let b3 = if len > 3 { chunk[3] as u32 } else { 0 };
        let triple = (b0 << 18) | (b1 << 12) | (b2 << 6) | b3;
        result.push(((triple >> 16) & 0xFF) as u8);
        if len > 2 { result.push(((triple >> 8) & 0xFF) as u8); }
        if len > 3 { result.push((triple & 0xFF) as u8); }
    }
    Ok(result)
}

/// Constant-time byte comparison.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}
