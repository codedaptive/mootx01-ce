import Foundation

/// The database-key operations production callers use.
///
/// Swift only: the Rust port has no Keychain store. Production callers keep
/// the concrete `KeychainKeyStore`; test support also conforms to this protocol (S-350).
public protocol DatabaseKeyStore: Sendable {
    /// Loads the existing key without minting, with KeychainKeyStore's hard-stop errors.
    func loadKey() throws -> Data

    /// Creates the first key, refusing an existing item as KeychainKeyStore does.
    func createFirstKey() throws -> Data

    /// Loads or creates a key with KeychainKeyStore's encrypted-estate directory refusal.
    func loadOrCreateKey(inDirectory directory: URL) throws -> Data

    /// Returns the existing key or nil without minting, as KeychainKeyStore does.
    func loadExistingKey() throws -> Data?

    /// Stores an existing key with KeychainKeyStore's length and duplicate checks.
    func storeKey(_ key: Data) throws

    /// Deletes the key idempotently, as KeychainKeyStore does.
    func deleteKey() throws
}

#if canImport(Security)
extension KeychainKeyStore: DatabaseKeyStore {}
#endif
