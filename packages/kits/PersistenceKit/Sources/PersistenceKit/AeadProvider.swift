// AeadProvider.swift
//
// The AEAD provider seam RowCrypto delegates every cryptographic operation to.

import Foundation

/// Abstract AEAD provider. A concrete type conforming to this protocol
/// is the single extension point for swapping the at-rest encryption
/// algorithm without changing any RowCrypto or storage call site.
///
/// Implementors MUST:
/// - Generate a fresh random nonce on every `encrypt` call (never reuse
///   a nonce under a given key — this is the fundamental GCM safety rule).
/// - Return `[nonce][tag][ciphertext]` in that order (12-byte nonce,
///   16-byte GCM tag for the default 96/128 GCM configuration). An
///   alternate layout is permitted only if the same provider's `decrypt`
///   consumes it.
/// - Throw on authentication failure — never return garbage plaintext
///   on a corrupt or tampered input.
/// - Never log the key or intermediate key material.
package protocol AeadProvider: Sendable {
    /// Encrypt `plaintext` under the 256-bit `key` bytes. Returns
    /// `[nonce][tag][ciphertext]`. A fresh random nonce is generated
    /// per call.
    func encrypt(_ plaintext: Data, key: Data) throws -> Data

    /// Decrypt `ciphertext` (layout `[nonce][tag][ciphertext]`) under
    /// the 256-bit `key` bytes. Throws on authentication failure or a
    /// malformed envelope.
    func decrypt(_ ciphertext: Data, key: Data) throws -> Data
}
