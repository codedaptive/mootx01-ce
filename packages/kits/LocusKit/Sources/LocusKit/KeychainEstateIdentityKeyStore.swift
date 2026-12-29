import Foundation
import MootProductIdentity
import Security

// MARK: - Keychain implementation (production)

/// Keychain-backed identity key store.
///
/// Each estate's Ed25519 private signing key is stored as a
/// `kSecClassGenericPassword` item keyed by the estate UUID string.
/// Items are accessible after the first device unlock (`kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly`),
/// so the key survives device restarts without requiring an interactive
/// unlock on every access — while still being device-bound and absent from
/// iCloud Keychain sync. Storing a key for an estate that already has one throws
/// `EstateError.identityKeyExists(estateID:)` and leaves the existing item unchanged.
///
/// Both `loadPrivateKey` and `storePrivateKey` are synchronous; the Security
/// framework's `SecItem*` family does not dispatch asynchronously on macOS/iOS.
public struct KeychainEstateIdentityKeyStore: EstateIdentityKeyStore {

    // The Keychain service name that scopes all estate identity keys.
    // kSecAttrAccount (the estate UUID string) distinguishes individual estates
    // within this service.
    private static let service = MootProductIdentity.Keychain.estateIdentityService

    public init() {}

    public func loadPrivateKey(forEstateID estateID: UUID) throws -> Data? {
        let query: [String: Any] = [
            kSecClass as String:       kSecClassGenericPassword,
            kSecAttrService as String: Self.service,
            kSecAttrAccount as String: estateID.uuidString,
            kSecReturnData as String:  true,
            kSecMatchLimit as String:  kSecMatchLimitOne,
        ]
        var item: CFTypeRef?
        let status = SecItemCopyMatching(query as CFDictionary, &item)
        // errSecItemNotFound means the key was never stored — not an error.
        if status == errSecItemNotFound { return nil }
        guard status == errSecSuccess else {
            throw EstateError.keychainError(status: Int32(status))
        }
        guard let data = item as? Data else {
            // The Keychain returned something that isn't a Data blob — treat
            // as a decode failure rather than silently returning wrong bytes.
            throw EstateError.keychainError(status: Int32(errSecDecode))
        }
        return data
    }

    public func storePrivateKey(_ keyData: Data, forEstateID estateID: UUID) throws {
        let attributes: [String: Any] = [
            kSecClass as String:       kSecClassGenericPassword,
            kSecAttrService as String: Self.service,
            kSecAttrAccount as String: estateID.uuidString,
            // Device-bound; never synced to iCloud Keychain; available after
            // first unlock post-restart. This matches the estate's own security
            // posture: the SQLite file is encrypted and device-bound, so the
            // signing key's accessibility should be the same.
            kSecAttrAccessible as String: kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly,
            kSecValueData as String:   keyData,
        ]
        let addStatus = SecItemAdd(attributes as CFDictionary, nil)
        if addStatus == errSecDuplicateItem {
            throw EstateError.identityKeyExists(estateID: estateID)
        }
        guard addStatus == errSecSuccess else {
            throw EstateError.keychainError(status: Int32(addStatus))
        }
    }

    /// Delete the estate's identity key from the Keychain. Reached through
    /// `GeniusLocusKit.disposeEstateIdentityKey(forEstateID:store:)`, whose
    /// intended caller is the elevated `mootx01 db delete` when an estate is
    /// permanently retired, so the Ed25519 signing key does not outlive the
    /// estate data. Any status other than success or `errSecItemNotFound` is
    /// thrown as `EstateError.keychainError`.
    ///
    /// Idempotent: `errSecItemNotFound` is treated as success, so calling
    /// this on an already-deleted or never-written estate UUID is safe.
    /// Matches the `KeychainKeyStore.deleteKey()` posture for the db-key.
    public func deletePrivateKey(forEstateID estateID: UUID) throws {
        let query: [String: Any] = [
            kSecClass as String:       kSecClassGenericPassword,
            kSecAttrService as String: Self.service,
            kSecAttrAccount as String: estateID.uuidString,
        ]
        let status = SecItemDelete(query as CFDictionary)
        switch status {
        case errSecSuccess, errSecItemNotFound:
            // Item deleted, or was never present — both are success for teardown.
            return
        default:
            throw EstateError.keychainError(status: Int32(status))
        }
    }
}
