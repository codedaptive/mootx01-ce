// RowCrypto.swift
//
// Per-row content-column crypto for the at-rest RowEncryption mode (Mode 2).
// The shared write/read seam that wires it into a storage backend is
// encryptedForWrite.swift and decryptedForRead.swift, with their siblings.
//
// These types live in PersistenceKit core (not in a single backend module)
// because BOTH the SQLite and PostgreSQL backends apply identical per-row
// content encryption. Sharing one implementation guarantees the two backends
// produce and consume the same `[nonce][tag][ciphertext]` envelope; that
// shared envelope is the cross-backend parity the substrate requires.
//
// Application-level per-record encryption, deliberately NOT whole-file
// SQLCipher: encrypting per row lets a machine read exactly the records whose
// key it holds and makes per-record keying fall out of the schema
// (federation disclosure controls Appendix A.1). Mode 3
// (FullDatabase / SQLCipher) is the orthogonal whole-file layer; it has no
// per-row analogue on PostgreSQL because the server owns the schema, so on
// Postgres the content seam is the only at-rest content protection.
//
// Algorithm: AES-GCM-256 (PAR-4-PK / PAR-5-PK seam design).
// Key size: 256-bit (32 bytes). Nonce: 96-bit, freshly random per
// encrypt (never reused under a given key — the fundamental GCM safety
// requirement). The 128-bit GCM tag authenticates the ciphertext, so a
// single flipped byte fails decryption rather than yielding garbage.
//
// Stored ciphertext layout: [12-byte nonce][16-byte tag][ciphertext].
// The nonce and tag travel with the payload so decrypt is self-contained
// from the stored bytes alone.
//
// Swappable seam (PAR-4-PK): RowCrypto delegates ALL cryptographic
// operations to an AeadProvider. The default provider is
// CryptoKitAeadProvider (backed by CryptoKit AES.GCM). A future
// FedRAMP/FIPS-validated provider drops in by conforming to AeadProvider
// and passing a different type to the seam functions — zero changes to
// RowCrypto or any storage call site.
//
// Mode 1 (plaintext) and Mode 3 (FullDatabase) never call RowCrypto — the
// seam functions short-circuit on `usesRowCrypto`, so there is no identity
// path here to maintain.

import Foundation
import CryptoKit

/// Per-row AES-GCM-256 encrypt/decrypt, delegating to the injected
/// `AeadProvider`. The `provider` parameter defaults to
/// `CryptoKitAeadProvider`, so call sites that omit it behave identically
/// to the default Apple-platform configuration.
///
/// The `SymmetricKey`-bearing overloads exist so that a backend holding
/// `EstateEncryptionConfig.key` as a `SymmetricKey?` does not need to change
/// its key representation. The key is converted to raw bytes internally — it
/// is never logged.
package enum RowCrypto {

    // MARK: Encrypt

    /// Encrypt `plaintext` under `key`, returning `[nonce][tag][ciphertext]`.
    /// A fresh random nonce is generated per call. Uses `CryptoKitAeadProvider`
    /// by default; pass an alternate conformer to swap the AEAD algorithm.
    package static func encrypt(
        _ plaintext: Data,
        key: SymmetricKey,
        provider: any AeadProvider = CryptoKitAeadProvider()
    ) throws -> Data {
        // Extract raw key bytes for the provider interface. The key material
        // is held in a temporary local Data and goes out of scope immediately
        // after the provider call — it is never stored or logged.
        let keyBytes = key.withUnsafeBytes { Data($0) }
        return try provider.encrypt(plaintext, key: keyBytes)
    }

    // MARK: Decrypt

    /// Decrypt bytes laid out as `[nonce][tag][ciphertext]` under `key`.
    /// Throws on a malformed envelope or on authentication failure. Uses
    /// `CryptoKitAeadProvider` by default.
    package static func decrypt(
        _ ciphertext: Data,
        key: SymmetricKey,
        provider: any AeadProvider = CryptoKitAeadProvider()
    ) throws -> Data {
        let keyBytes = key.withUnsafeBytes { Data($0) }
        return try provider.decrypt(ciphertext, key: keyBytes)
    }
}
