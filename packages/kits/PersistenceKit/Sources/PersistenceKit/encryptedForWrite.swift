// encryptedForWrite.swift
//
// The write half of the shared per-row content-crypto seam.

import Foundation
import CryptoKit

/// Encrypt `table`'s protected text columns and stamp the key identifier
/// when the estate uses per-row encryption (Mode 2 / RowEncryption).
/// Returns `values` unchanged for plaintext, for FullDatabase (the whole
/// file is encrypted by SQLCipher, so the per-row seam is a no-op), for a
/// table that declares no protected columns, and for rows carrying no
/// protected text.
///
/// `table` is required and has no default. A defaulted table name would
/// re-create the untargeted by-name interception this seam exists to
/// remove; making the compiler enumerate the call sites is the control that
/// keeps a new backend from silently sealing the wrong table.
///
/// Empty-string text is passed through unsealed: the only empty-text write
/// in the schema is the expunge/zeroization scrub (`content = ""`), which
/// must stay a plaintext-empty erasure marker — the same exemption
/// `assertContentKeyIDInvariant` documents (#76). A representation-only
/// UPDATE (a value map with "ssc_facts" but no "content") is sealed and
/// keyID-stamped exactly like a content write, so the SSC-facts write
/// path never persists plaintext derived text on an encrypting estate.
package func encryptedForWrite(
    _ values: [String: TypedValue],
    table: String,
    config: EstateEncryptionConfig,
    provider: any AeadProvider = CryptoKitAeadProvider()
) throws -> [String: TypedValue] {
    guard config.usesRowCrypto,
          let key = config.key,
          let keyID = config.keyIdentifier else {
        return values
    }
    var out = values
    var sealedAny = false
    for column in rowCryptoProtectedColumns(for: table) {
        guard case .text(let plaintext)? = values[column], !plaintext.isEmpty else { continue }
        out[column] = .blob(try RowCrypto.encrypt(Data(plaintext.utf8), key: key, provider: provider))
        sealedAny = true
    }
    if sealedAny {
        out[rowCryptoKeyIDColumn] = .text(keyID)
    }
    return out
}
