import Foundation

public protocol GLKEstateKeyCustody: Sendable {
    /// Read without creating, rejecting malformed bytes with a posture error.
    func probeExistingKey(account: String, accessGroup: String?) throws -> Data?

    /// Check item presence without validating its key bytes.
    func keyItemExists(account: String, accessGroup: String?) throws -> Bool

    /// Load without creating, returning nil only when no item exists.
    func loadExistingKey(account: String, accessGroup: String?) throws -> Data?

    /// Load the existing key, throwing the store's fix-it when it cannot be used.
    func loadKey(account: String, accessGroup: String?) throws -> Data

    /// Create the first key, refusing an account that already holds an item.
    func createFirstKey(account: String, accessGroup: String?) throws -> Data

    /// Store an existing key without overwriting an occupied account.
    func storeKey(_ key: Data, account: String, accessGroup: String?) throws

    /// Delete the account's item; a missing item is success.
    func deleteKey(account: String, accessGroup: String?) throws
}
