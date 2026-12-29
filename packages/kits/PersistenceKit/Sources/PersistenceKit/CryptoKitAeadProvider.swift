// CryptoKitAeadProvider.swift
//
// The default AeadProvider, backed by CryptoKit AES-GCM.

import Foundation
import CryptoKit

/// The default `AeadProvider` backed by Apple CryptoKit's AES-GCM
/// implementation. This is the concrete type used on all Apple platforms
/// in the absence of an injected alternative.
///
/// A FedRAMP/FIPS-validated replacement drops in by supplying a different
/// `AeadProvider` conformer to the seam functions. The ciphertext layout
/// ([nonce][tag][ciphertext]) is identical so existing persisted rows
/// remain decryptable after a provider swap.
package struct CryptoKitAeadProvider: AeadProvider {

    package init() {}

    // The nonce and tag sizes are fixed by the AES-GCM-256 algorithm and
    // must match what the RowCrypto decode path expects.
    private static let nonceByteCount = 12  // 96-bit AES-GCM nonce
    private static let tagByteCount   = 16  // 128-bit GCM authentication tag

    /// Encrypt `plaintext` under `key` (32 raw bytes). Generates a fresh
    /// cryptographically random 96-bit nonce per call. Returns
    /// `[12-byte nonce][16-byte tag][ciphertext]`.
    ///
    /// Never logs `key` or intermediate material.
    package func encrypt(_ plaintext: Data, key keyBytes: Data) throws -> Data {
        let symKey = SymmetricKey(data: keyBytes)
        // CryptoKit generates a cryptographically random nonce when called
        // with no arguments — this is the fresh-per-encrypt requirement.
        let nonce = AES.GCM.Nonce()
        let sealed = try AES.GCM.seal(plaintext, using: symKey, nonce: nonce)
        var out = Data()
        out.append(contentsOf: nonce)   // 12 bytes
        out.append(sealed.tag)          // 16 bytes
        out.append(sealed.ciphertext)   // variable length
        return out
    }

    /// Decrypt `ciphertext` (layout `[12-byte nonce][16-byte tag][payload]`)
    /// under `key` (32 raw bytes). Throws `StorageError.backendError` for a
    /// truncated envelope and `CryptoKitError` for an authentication failure.
    ///
    /// Never logs `key` or intermediate material.
    package func decrypt(_ ciphertext: Data, key keyBytes: Data) throws -> Data {
        let header = Self.nonceByteCount + Self.tagByteCount
        guard ciphertext.count >= header else {
            throw StorageError.backendError(
                underlying: "RowCrypto: ciphertext shorter than nonce+tag header"
            )
        }
        // Copy into 0-based Data so subdata offsets are stable regardless
        // of the incoming Data's start index.
        let bytes = Data(ciphertext)
        let nonceData = bytes.subdata(in: 0..<Self.nonceByteCount)
        let tag      = bytes.subdata(in: Self.nonceByteCount..<header)
        let payload  = bytes.subdata(in: header..<bytes.count)
        let symKey = SymmetricKey(data: keyBytes)
        let nonce  = try AES.GCM.Nonce(data: nonceData)
        let box    = try AES.GCM.SealedBox(nonce: nonce, ciphertext: payload, tag: tag)
        return try AES.GCM.open(box, using: symKey)
    }
}
