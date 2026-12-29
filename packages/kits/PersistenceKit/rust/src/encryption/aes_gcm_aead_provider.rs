//! `AesGcmAeadProvider`: the default `AeadProvider`, backed by RustCrypto `aes-gcm`, and its test-only nonce seam.

use aes_gcm::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    Aes256Gcm, Key, Nonce,
};

use super::AeadProvider;

/// The default `AeadProvider` backed by the `aes-gcm` RustCrypto crate
/// (AES-GCM-256). This is the concrete type used in the absence of an
/// injected alternative.
///
/// A FedRAMP/FIPS-validated replacement drops in by implementing
/// `AeadProvider` and injecting it at `RowCrypto` call time. The
/// ciphertext layout (`[nonce][tag][ciphertext]`) is the one both ports share, so
/// persisted rows are cross-decryptable.
///
/// C-1 per-crate exception: `aes-gcm` is the first approved external
/// crypto crate. Rationale: at-rest AEAD, not conformance-gated (random
/// nonce makes per-call output non-deterministic); hand-rolling an AEAD
/// is never acceptable. See `the Rust AES-GCM seam`.
pub struct AesGcmAeadProvider;

/// Byte counts fixed by AES-GCM-256 (the shared layout).
const NONCE_LEN: usize = 12; // 96-bit AES-GCM nonce
const TAG_LEN: usize = 16;   // 128-bit GCM authentication tag

impl AeadProvider for AesGcmAeadProvider {
    /// Encrypt `plaintext` under `key` (32 raw bytes).
    /// Generates a cryptographically random 96-bit nonce per call.
    /// Returns `[12-byte nonce][16-byte tag][ciphertext]`.
    ///
    /// Never logs `key` or intermediate material.
    fn encrypt(&self, plaintext: &[u8], key: &[u8]) -> Result<Vec<u8>, String> {
        let k = Key::<Aes256Gcm>::from_slice(key);
        let cipher = Aes256Gcm::new(k);
        // Generate a fresh cryptographically random nonce per call.
        let nonce_arr = Aes256Gcm::generate_nonce(&mut OsRng);
        // `aes-gcm` returns ciphertext + appended tag in one slice.
        let ct_with_tag = cipher
            .encrypt(&nonce_arr, plaintext)
            .map_err(|e| format!("AesGcmAeadProvider::encrypt: {e}"))?;

        // `ct_with_tag` layout: ciphertext ‖ tag (tag appended last by aes-gcm).
        // Our wire layout: [nonce][tag][ciphertext], so the two are rearranged here
        // to keep the stored format portable.
        let ct_len = ct_with_tag.len().saturating_sub(TAG_LEN);
        let (ct_bytes, tag_bytes) = ct_with_tag.split_at(ct_len);

        let mut out = Vec::with_capacity(NONCE_LEN + TAG_LEN + ct_bytes.len());
        out.extend_from_slice(&nonce_arr);  // 12 bytes
        out.extend_from_slice(tag_bytes);   // 16 bytes
        out.extend_from_slice(ct_bytes);    // payload
        Ok(out)
    }

    /// Decrypt `ciphertext` (layout `[12-byte nonce][16-byte tag][payload]`)
    /// under `key` (32 raw bytes). Returns an error on authentication failure
    /// or a truncated envelope.
    ///
    /// Never logs `key` or intermediate material.
    fn decrypt(&self, ciphertext: &[u8], key: &[u8]) -> Result<Vec<u8>, String> {
        let header = NONCE_LEN + TAG_LEN;
        if ciphertext.len() < header {
            return Err(format!(
                "RowCrypto: ciphertext shorter than nonce+tag header ({} bytes)",
                ciphertext.len()
            ));
        }
        let nonce_bytes = &ciphertext[..NONCE_LEN];
        let tag_bytes   = &ciphertext[NONCE_LEN..header];
        let payload     = &ciphertext[header..];

        let k = Key::<Aes256Gcm>::from_slice(key);
        let cipher = Aes256Gcm::new(k);
        let nonce = Nonce::from_slice(nonce_bytes);

        // `aes-gcm` expects ciphertext ‖ tag (tag appended). Reconstruct
        // that layout from our wire format ([nonce][tag][ct]).
        let mut ct_with_tag = Vec::with_capacity(payload.len() + TAG_LEN);
        ct_with_tag.extend_from_slice(payload);
        ct_with_tag.extend_from_slice(tag_bytes);

        cipher
            .decrypt(nonce, ct_with_tag.as_slice())
            .map_err(|e| format!("AesGcmAeadProvider::decrypt: authentication failure: {e}"))
    }
}

// Inherent impl block for test-only helpers on AesGcmAeadProvider.
#[cfg(test)]
impl AesGcmAeadProvider {
    /// Encrypt `plaintext` under `key` with a caller-supplied `nonce` (12 bytes).
    /// Exposed only for tests that need a deterministic ciphertext to verify
    /// cross-port envelope format checks. Production callers always use the
    /// `AeadProvider::encrypt` method, which generates a fresh random nonce
    /// via OsRng — never call this in non-test code.
    ///
    /// # Security note
    /// Reusing a nonce under the same key breaks AES-GCM confidentiality and
    /// authenticity. This seam exists only so tests can produce a known-nonce
    /// envelope for the fixture; it is compiled out of release builds.
    pub fn encrypt_with_nonce(
        &self,
        plaintext: &[u8],
        key: &[u8],
        nonce_bytes: &[u8; 12],
    ) -> Result<Vec<u8>, String> {
        let k = Key::<Aes256Gcm>::from_slice(key);
        let cipher = Aes256Gcm::new(k);
        let nonce = Nonce::from_slice(nonce_bytes);
        let ct_with_tag = cipher
            .encrypt(nonce, plaintext)
            .map_err(|e| format!("AesGcmAeadProvider::encrypt_with_nonce: {e}"))?;
        let ct_len = ct_with_tag.len().saturating_sub(TAG_LEN);
        let (ct_bytes, tag_bytes) = ct_with_tag.split_at(ct_len);
        let mut out = Vec::with_capacity(NONCE_LEN + TAG_LEN + ct_bytes.len());
        out.extend_from_slice(nonce_bytes);
        out.extend_from_slice(tag_bytes);
        out.extend_from_slice(ct_bytes);
        Ok(out)
    }
}
