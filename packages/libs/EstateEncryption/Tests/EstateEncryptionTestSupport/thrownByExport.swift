import EstateEncryption
import Foundation

private typealias Migrator = EstateEncryptionMigrator

/// The error `exportEncryptedCopy` throws for this source, destination and key, or nil when the
/// export returns. A throw is returned as `any Error` so a test sees whatever was thrown, even a
/// type other than `MigrationError`.
public func thrownByExport(from source: URL, to destination: URL, key: Data) -> (any Error)? {
    do {
        try Migrator.exportEncryptedCopy(from: source, to: destination, key: key)
        return nil
    } catch {
        return error
    }
}
