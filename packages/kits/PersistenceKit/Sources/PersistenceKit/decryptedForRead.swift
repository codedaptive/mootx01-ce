// decryptedForRead.swift
//
// The read half of the shared per-row content-crypto seam, with the sealed
// hex-envelope decoding only it uses.

import Foundation
import CryptoKit

/// Decrypt `table`'s protected text columns when the row carries a non-null
/// keyID (an encrypted row) and the estate holds the key. Returns `values`
/// unchanged for Mode 1, for a table that declares no protected columns,
/// or for plaintext rows (null keyID).
///
/// `table` is required and has no default, for the same reason it is on
/// `encryptedForWrite`: read and write must agree on which columns are
/// sealed, and only an explicit table name can guarantee that.
///
/// A protected column is opened when it holds the envelope as `.blob`, or
/// as `.text` in the sealed hex form `sealedHexEnvelope` accepts: PostgreSQL
/// keeps protected columns as TEXT, so its write path binds the envelope as
/// `"\x"` + lowercase hex. Both forms open through the same decrypt, so a
/// failure throws the same way. A plaintext value that happens to be in the
/// sealed hex form is therefore opened, and throws. Any other plaintext
/// passes through untouched; that is what lets an estate written before a
/// column joined the protected set keep reading correctly alongside newly
/// sealed rows.
///
/// The row's keyID must match this estate's key identifier. In the
/// single-key model of Mode 2 that is the only key the estate holds,
/// so a mismatch means the row was sealed under a different key we
/// cannot open — pass it through unchanged (still ciphertext) rather
/// than attempt a decrypt that AES-GCM would only reject as an auth
/// failure. This makes the single-key path correct by construction and
/// keeps the seam ready for a future multi-key registry lookup.
package func decryptedForRead(
    _ values: [String: TypedValue],
    table: String,
    config: EstateEncryptionConfig,
    provider: any AeadProvider = CryptoKitAeadProvider()
) throws -> [String: TypedValue] {
    guard config.usesRowCrypto,
          let key = config.key,
          case .text(let keyID)? = values[rowCryptoKeyIDColumn], !keyID.isEmpty,
          keyID == config.keyIdentifier else {
        return values
    }
    var out = values
    for column in rowCryptoProtectedColumns(for: table) {
        let cipher: Data
        switch values[column] {
        case .blob(let bytes)?: cipher = bytes
        case .text(let text)?:
            guard let bytes = sealedHexEnvelope(text) else { continue }
            cipher = bytes
        default: continue
        }
        out[column] = .text(String(decoding: try RowCrypto.decrypt(cipher, key: key, provider: provider), as: UTF8.self))
    }
    return out
}

/// The envelope bytes of `text` when it is `"\x"` followed by an even-length
/// run of lowercase hex decoding to at least 28 bytes (nonce 12 + tag 16, the
/// smallest envelope `RowCrypto.encrypt` makes); nil for anything else.
private func sealedHexEnvelope(_ text: String) -> Data? {
    let utf8 = Array(text.utf8)
    guard utf8.count >= 2 + 2 * 28, utf8.count % 2 == 0,
          utf8[0] == UInt8(ascii: "\\"), utf8[1] == UInt8(ascii: "x") else { return nil }
    var bytes = Data(capacity: (utf8.count - 2) / 2)
    var index = 2
    while index < utf8.count {
        guard let high = lowercaseHexNibble(utf8[index]),
              let low = lowercaseHexNibble(utf8[index + 1]) else { return nil }
        bytes.append(high << 4 | low)
        index += 2
    }
    return bytes
}

private func lowercaseHexNibble(_ char: UInt8) -> UInt8? {
    switch char {
    case UInt8(ascii: "0")...UInt8(ascii: "9"): char - UInt8(ascii: "0")
    case UInt8(ascii: "a")...UInt8(ascii: "f"): char - UInt8(ascii: "a") + 10
    default: nil
    }
}
