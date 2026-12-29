// SQLCipherRawKey.swift
//
// The one check every SQL site applies before it writes the whole-file key
// into a statement (PERSISTENCEKIT_SPEC B-12, "The key form").

/// The form of the SQLCipher whole-file key where it is written into SQL.
///
/// SQLCipher reads `"x'<hex>'"` as a raw key only when the hex is exactly 64
/// characters (32 bytes). Any other text inside the quotes is taken as a
/// passphrase and run through the KDF, so a malformed key does not fail: it
/// keys the file with a different, derived key. The key cannot be bound as a
/// parameter (a bound key also takes the passphrase path), so it is
/// interpolated, and the check is what keeps it to hex.
///
/// The check counts and tests UTF-8 bytes, not `Character`s:
/// `Character.isHexDigit` accepts fullwidth digits, and a combining mark can
/// join a quote into one `Character`.
package enum SQLCipherRawKey {
    /// The raw key length SQLCipher takes as a cipher key: 256 bits.
    package static let byteCount = 32

    /// The refusal text. Fixed, so it can never carry the key.
    package static let refusalReason =
        "the whole-file key is not a 32-byte raw key (64 ASCII hex characters)"

    /// The literal `"x'<hex>'"` for `keyHex`, for `PRAGMA key = <literal>` or
    /// `ATTACH ... KEY <literal>`.
    ///
    /// - Returns: `nil` when `keyHex` is `nil` or empty: no key, so the caller
    ///   issues no `PRAGMA key` and attaches with `KEY ''` (plaintext).
    /// - Throws: `StorageError.invalidConfiguration` with `refusalReason` when
    ///   `keyHex` is anything but exactly 64 ASCII hex bytes, either case.
    package static func literal(forKeyHex keyHex: String?) throws -> String? {
        guard let keyHex, !keyHex.isEmpty else { return nil }
        let bytes = keyHex.utf8
        let isRawKeyHex = bytes.count == byteCount * 2 && bytes.allSatisfy { byte in
            (byte >= 0x30 && byte <= 0x39)          // 0-9
                || (byte >= 0x41 && byte <= 0x46)   // A-F
                || (byte >= 0x61 && byte <= 0x66)   // a-f
        }
        guard isRawKeyHex else {
            throw StorageError.invalidConfiguration(reason: refusalReason)
        }
        return "\"x'\(keyHex)'\""
    }
}
