import Foundation

extension EstateEncryptionMigrator {
    /// Lowercase hex of the raw 32-byte estate key, for `KEY "x'<hex>'"`.
    /// Never log or embed the result in errors.
    public static func keyHex(_ key: Data) -> String {
        key.map { String(format: "%02x", $0) }.joined()
    }
}
