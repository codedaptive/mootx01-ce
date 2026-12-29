import Foundation

// MARK: - In-memory implementation (tests)

/// In-memory identity key store for use in tests.
///
/// Avoids Keychain entitlement requirements and cross-test Keychain pollution.
/// A second store for the same estate throws `EstateError.identityKeyExists(estateID:)`
/// without changing the first key, matching the Keychain implementation.
/// Each test that needs to inspect the stored key passes its own
/// `InMemoryEstateIdentityKeyStore` instance to `Estate.open`, then calls
/// `_storedPrivateKey(forEstateID:)` after the estate is closed to assert
/// the key was persisted to the store rather than the manifest table.
///
/// `@unchecked Sendable`: an `NSLock` serialises all dictionary mutations;
/// the `Dictionary<UUID, Data>` is never accessed concurrently without the
/// lock held. `NSLock` is safe to use from Swift concurrency (non-isolated
/// usage, never held across suspension points).
public final class InMemoryEstateIdentityKeyStore: EstateIdentityKeyStore, @unchecked Sendable {

    private var store: [UUID: Data] = [:]
    private let lock = NSLock()

    public init() {}

    public func loadPrivateKey(forEstateID estateID: UUID) throws -> Data? {
        lock.withLock { store[estateID] }
    }

    public func storePrivateKey(_ keyData: Data, forEstateID estateID: UUID) throws {
        try lock.withLock {
            guard store[estateID] == nil else {
                throw EstateError.identityKeyExists(estateID: estateID)
            }
            store[estateID] = keyData
        }
    }

    /// Remove the private key for the given estate UUID from the in-memory
    /// dictionary. Idempotent: deleting a UUID that was never stored is a no-op.
    public func deletePrivateKey(forEstateID estateID: UUID) throws {
        _ = lock.withLock { store.removeValue(forKey: estateID) }
    }

    /// TEST-ONLY — read back the stored private key bytes for inspection.
    /// Only call from test code. Never call from production paths.
    public func _storedPrivateKey(forEstateID estateID: UUID) -> Data? {
        lock.withLock { store[estateID] }
    }
}
