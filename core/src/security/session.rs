//! Session key management and message authentication.

use crate::{Result, SwiftDropError};
use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// Session keys derived from pairing.
#[derive(Debug, Clone)]
pub struct SessionKeys {
    pub session_key: [u8; 32],
    pub our_public_key: [u8; 32],
    pub peer_public_key: [u8; 32],
}

impl SessionKeys {
    /// Compute HMAC for a control message payload.
    pub fn sign(&self, data: &[u8]) -> Result<Vec<u8>> {
        let mut mac = HmacSha256::new_from_slice(&self.session_key)
            .map_err(|e| SwiftDropError::Protocol(format!("HMAC sign init: {}", e)))?;
        mac.update(data);
        Ok(mac.finalize().into_bytes().to_vec())
    }

    /// Verify HMAC for a control message payload.
    pub fn verify(&self, data: &[u8], expected_hmac: &[u8]) -> Result<()> {
        let mut mac = HmacSha256::new_from_slice(&self.session_key)
            .map_err(|e| SwiftDropError::Protocol(format!("HMAC verify init: {}", e)))?;
        mac.update(data);
        mac.verify_slice(expected_hmac)
            .map_err(|_| SwiftDropError::AuthFailed("Message HMAC verification failed".into()))
    }

    /// Derive a sub-key for a specific purpose (e.g., per-stream encryption).
    pub fn derive_subkey(&self, purpose: &[u8]) -> Result<[u8; 32]> {
        let hk = hkdf::Hkdf::<Sha256>::new(None, &self.session_key);
        let mut subkey = [0u8; 32];
        hk.expand(purpose, &mut subkey)
            .map_err(|e| SwiftDropError::Protocol(format!("Subkey derivation failed: {}", e)))?;
        Ok(subkey)
    }
}
