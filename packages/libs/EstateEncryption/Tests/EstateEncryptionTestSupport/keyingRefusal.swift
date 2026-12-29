import EstateEncryption

/// The error the export must throw for a key that is not 32 bytes. The detail is the fixed text
/// the `openRaw` refusal uses, so the error never echoes the key.
public func keyingRefusal() -> EstateEncryptionMigrator.MigrationError {
    .sqlite(step: "keying", detail: "the key is not a 32-byte raw key")
}
