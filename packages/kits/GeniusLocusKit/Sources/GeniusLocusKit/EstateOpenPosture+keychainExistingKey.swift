#if canImport(Security) && canImport(PersistenceKitSQLite)
import Foundation

extension EstateOpenPosture {

    /// The existing key for a path whose declaration is already settled, read from the
    /// Keychain custody. Never creates a key and reads no manifest.
    package static func keychainExistingKey(databaseURL: URL) throws -> Data {
        try custodyExistingKey(databaseURL: databaseURL, custody: KeychainEstateKeyCustody())
    }
}
#endif
