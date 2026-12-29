//! `AeadProvider`: the swappable AEAD seam.

/// Abstract AEAD provider. A concrete type implementing this trait is the
/// single extension point for swapping the at-rest encryption algorithm
/// without changing any `RowCrypto` or storage call site.
///
/// Implementors MUST:
/// - Generate a fresh random nonce on every `encrypt` call (never reuse a
///   nonce under a given key — the fundamental GCM safety requirement).
/// - Return `[12-byte nonce][16-byte GCM tag][ciphertext]` (the layout
///   shared with the Swift side for cross-decryptability). An alternate
///   layout is permitted only if the same provider's `decrypt` consumes it.
/// - Return `Err` on authentication failure — never return corrupted
///   plaintext on a tampered or incorrect-key input.
/// - Never log the key or intermediate key material.
pub trait AeadProvider: Send + Sync {
    /// Encrypt `plaintext` under the 256-bit `key` bytes (32 bytes raw).
    /// Returns `[nonce][tag][ciphertext]`. A fresh random nonce is generated
    /// per call.
    fn encrypt(&self, plaintext: &[u8], key: &[u8]) -> Result<Vec<u8>, String>;

    /// Decrypt `ciphertext` (layout `[nonce][tag][payload]`) under the
    /// 256-bit `key` bytes. Returns an error on authentication failure or
    /// a malformed envelope.
    fn decrypt(&self, ciphertext: &[u8], key: &[u8]) -> Result<Vec<u8>, String>;
}
