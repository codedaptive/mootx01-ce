//! `RowCrypto`: per-row encrypt and decrypt through the injected `AeadProvider`.

use super::AeadProvider;

/// Per-row AES-GCM-256 encrypt/decrypt, delegating to the injected
/// `AeadProvider`. Defaults to `AesGcmAeadProvider` when no provider is
/// supplied, so call sites that do not inject one get the default.
pub struct RowCrypto;

impl RowCrypto {
    /// Encrypt `plaintext` under `key` (raw key bytes), returning
    /// `[nonce][tag][ciphertext]`. Uses `AesGcmAeadProvider` by default.
    ///
    /// Never logs `key`.
    pub fn encrypt(
        plaintext: &[u8],
        key: &[u8],
        provider: &dyn AeadProvider,
    ) -> Result<Vec<u8>, String> {
        provider.encrypt(plaintext, key)
    }

    /// Decrypt `ciphertext` (layout `[nonce][tag][ciphertext]`) under `key`
    /// (raw key bytes). Throws on a malformed envelope or authentication
    /// failure. Uses `AesGcmAeadProvider` by default.
    ///
    /// Never logs `key`.
    pub fn decrypt(
        ciphertext: &[u8],
        key: &[u8],
        provider: &dyn AeadProvider,
    ) -> Result<Vec<u8>, String> {
        provider.decrypt(ciphertext, key)
    }
}
