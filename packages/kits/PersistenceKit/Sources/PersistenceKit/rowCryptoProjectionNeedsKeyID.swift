// rowCryptoProjectionNeedsKeyID.swift

import Foundation

/// True when an explicit column projection of `table` reads a protected
/// column but omits `keyID`.
///
/// `decryptedForRead` cannot open a sealed value without the row's key
/// identifier, so such a projection would hand back ciphertext bytes where
/// the caller expects text — and silently, because `.blob` is a legal
/// `TypedValue` that a decoder reads as an absent string. A backend that
/// supports projection adds `keyID` to the SELECT when this returns true,
/// then removes it from the row it returns, leaving the caller's projection
/// contract unchanged.
///
/// False for a nil or empty projection (both select every column, so
/// `keyID` already rides along) and false on non-encrypting estates, where
/// nothing is sealed in the first place.
package func rowCryptoProjectionNeedsKeyID(
    table: String,
    columns: [String]?,
    config: EstateEncryptionConfig
) -> Bool {
    guard config.usesRowCrypto,
          let columns, !columns.isEmpty,
          !columns.contains(rowCryptoKeyIDColumn) else { return false }
    let protected = Set(rowCryptoProtectedColumns(for: table))
    return columns.contains { protected.contains($0) }
}
