// EstateEncryptionConfig.swift
//
// Per-estate at-rest encryption configuration: the `EncryptionMode`, the key
// identifier and the data key.

import Foundation
import CryptoKit

public struct EstateEncryptionConfig: Sendable {
    /// The at-rest encryption mode.
    public let mode: EncryptionMode
    public let keyIdentifier: String?
    package let key: SymmetricKey?

    /// Designated initializer. `package` so callers outside the package use
    /// the mode-based convenience initializer, which enforces the
    /// key/identifier invariants per mode.
    package init(mode: EncryptionMode, keyIdentifier: String?, key: SymmetricKey?) {
        self.mode = mode
        self.keyIdentifier = keyIdentifier
        self.key = key
    }

    public init(_ mode: EncryptionMode) {
        switch mode {
        case .plaintext, .off:
            self.init(mode: mode, keyIdentifier: nil, key: nil)
        case .rowEncryption, .fullDatabase:
            self.init(
                mode: mode,
                keyIdentifier: UUID().uuidString,
                key: SymmetricKey(size: .bits256)
            )
        }
    }

    /// The default, zero-change configuration: plaintext at rest.
    public static let plaintext = EstateEncryptionConfig(.plaintext)

    public static let off = EstateEncryptionConfig(.off)

    /// Build a FullDatabase config from a caller-supplied 256-bit key — the
    /// per-install key loaded from the Keychain (Secure-Enclave-wrapped on
    /// Apple). Used by the resident services so every connection opens the
    /// estate with the same SQLCipher key.
    public static func fullDatabase(key: Data) -> EstateEncryptionConfig {
        EstateEncryptionConfig(
            mode: .fullDatabase,
            keyIdentifier: "install-whole-file",
            key: SymmetricKey(data: key)
        )
    }

    /// True only for the per-row encrypting mode (Mode 2 / RowEncryption).
    /// FullDatabase (Mode 3) protects the whole file via SQLCipher at the
    /// connection layer, so the per-row content/keyID seam is a no-op for it.
    package var usesRowCrypto: Bool { mode == .rowEncryption }

    /// The whole-file SQLCipher key as lowercase hex, for FullDatabase estates
    /// only (`nil` otherwise — no whole-file key, so a normal SQLite file). The
    /// SQLite backend issues `PRAGMA key = "x'<hex>'"`, which uses the bytes as
    /// the raw 256-bit cipher key (no passphrase KDF — the key is full-entropy).
    /// Never logged.
    ///
    /// Throws `StorageError.invalidConfiguration` (`SQLCipherRawKey.refusalReason`)
    /// when the FullDatabase key is not `SQLCipherRawKey.byteCount` bytes, so a
    /// key of the wrong length is refused where the estate or shard is opened.
    /// A zero-byte key in particular never becomes an empty hex, which every
    /// SQL site reads as "no key" and would open plaintext.
    package var fullDatabaseKeyHex: String? {
        get throws {
            guard mode == .fullDatabase, let key else { return nil }
            guard key.bitCount == SQLCipherRawKey.byteCount * 8 else {
                throw StorageError.invalidConfiguration(reason: SQLCipherRawKey.refusalReason)
            }
            return hex(of: key)
        }
    }

    /// Lowercase hex of the key bytes.
    private func hex(of key: SymmetricKey) -> String {
        key.withUnsafeBytes { raw in
            raw.map { String(format: "%02x", $0) }.joined()
        }
    }
}
