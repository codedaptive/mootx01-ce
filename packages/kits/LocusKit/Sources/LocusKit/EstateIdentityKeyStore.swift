import Foundation

/// Protocol for persisting the estate's Ed25519 private signing key outside the
/// manifest table. The production implementation writes to and reads from the
/// Keychain (kSecClassGenericPassword, device-bound). Tests inject
/// `InMemoryEstateIdentityKeyStore` to avoid Keychain entitlement requirements
/// and cross-test Keychain pollution.
///
/// All conforming types must be `Sendable` because `Estate` (a Swift actor)
/// stores a key-store instance and accesses it from the actor's isolation domain.
///
/// Keychain item attributes used by `KeychainEstateIdentityKeyStore`:
///   - `kSecClass`: kSecClassGenericPassword
///   - `kSecAttrService`: "com.mootx01.estate.identity"
///   - `kSecAttrAccount`: the estate UUID string (stable across process restarts)
///   - `kSecAttrAccessible`: kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
///
/// This ensures the signing key is device-bound, never leaves the device in a
/// backup or iCloud Keychain sync, and is available as soon as the device has
/// been unlocked once after a restart — matching the accessibility posture of
/// the estate itself (which cannot be opened from SQLite without device access).
public protocol EstateIdentityKeyStore: Sendable {

    /// Load the raw 32-byte Curve25519 private signing key bytes for the given
    /// estate UUID, or nil if no key has been stored yet (e.g. after a Keychain
    /// wipe, or for an estate with no key in the Keychain yet).
    func loadPrivateKey(forEstateID estateID: UUID) throws -> Data?

    /// Persist the raw 32-byte Curve25519 private signing key bytes for the given
    /// estate UUID. Throws `EstateError.identityKeyExists(estateID:)` when a key
    /// is already stored for that UUID; never overwrites the stored bytes.
    func storePrivateKey(_ keyData: Data, forEstateID estateID: UUID) throws

    /// Delete the private signing key for the given estate UUID from persistent
    /// storage, so the key does not outlive the data it identifies.
    ///
    /// Reached through `GeniusLocusKit.disposeEstateIdentityKey(forEstateID:store:)`,
    /// whose intended caller is the elevated `mootx01 db delete` when an estate
    /// is permanently retired. Must be idempotent: an absent item is NOT an
    /// error (mirrors `KeychainKeyStore.deleteKey()` for the db-key).
    ///
    /// For in-memory implementations this removes the entry from the in-memory
    /// dictionary, making the key unreachable from any subsequent call.
    func deletePrivateKey(forEstateID estateID: UUID) throws
}
