import Foundation
import MootProductIdentity
import PersistenceKit
@testable import GeniusLocusKit

/// An isolated custody for posture tests (S-324, R-326). A nil group searches
/// all groups on reads and deletes, while writes use the default group.
final class InMemoryEstateKeyCustody: GLKEstateKeyCustody, @unchecked Sendable {
    /// Identifies an item by account and access group.
    private struct Item: Hashable {
        let account: String
        let group: String?
    }

    private let lock = NSLock()
    private var items: [Item: Data] = [:]

    /// Find an item in the named group, or in any group when none is named.
    private func find(account: String, accessGroup: String?) -> Data? {
        if let accessGroup { return items[Item(account: account, group: accessGroup)] }
        return items.first { $0.key.account == account }?.value
    }

    /// Probe without creating, rejecting a malformed stored key.
    func probeExistingKey(account: String, accessGroup: String?) throws -> Data? {
        try lock.withLock {
            guard let key = find(account: account, accessGroup: accessGroup) else { return nil }
            guard key.count == EstateOpenPosture.keyByteCount else {
                throw EstateOpenPosture.Error.malformedKey(count: key.count)
            }
            return key
        }
    }

    /// Check item presence without validating its bytes.
    func keyItemExists(account: String, accessGroup: String?) throws -> Bool {
        lock.withLock { find(account: account, accessGroup: accessGroup) != nil }
    }

    /// Load an existing key, refusing malformed stored data.
    func loadExistingKey(account: String, accessGroup: String?) throws -> Data? {
        try lock.withLock {
            guard let key = find(account: account, accessGroup: accessGroup) else { return nil }
            guard key.count == EstateOpenPosture.keyByteCount else {
                throw StorageError.backendError(underlying: "keychain: malformed estate key")
            }
            return key
        }
    }

    /// Load an existing key or return the production missing-key fix-it.
    func loadKey(account: String, accessGroup: String?) throws -> Data {
        guard let key = try loadExistingKey(account: account, accessGroup: accessGroup) else {
            let service = MootProductIdentity.Keychain.estateKeyService
            throw StorageError.backendUnavailable(reason:
                "the estate key (Keychain service \(service), account \(account)) is not in the Keychain. "
                + "MOOTx01 will not make a new key: a new key cannot open estates encrypted with the old one. "
                + "Restore the Keychain item from your own backup (or a Keychain backup of this Mac), then start again.")
        }
        return key
    }

    /// Create a random first key; an occupied group throws duplicateKey.
    func createFirstKey(account: String, accessGroup: String?) throws -> Data {
        try lock.withLock {
            let item = Item(account: account, group: accessGroup)
            guard items[item] == nil else { throw StorageError.duplicateKey(table: "keychain", key: account) }
            var generator = SystemRandomNumberGenerator()
            let key = Data((0..<EstateOpenPosture.keyByteCount).map { _ in UInt8.random(in: .min ... .max, using: &generator) })
            items[item] = key
            return key
        }
    }

    /// Store a valid key only when the named group has no item.
    func storeKey(_ key: Data, account: String, accessGroup: String?) throws {
        try lock.withLock {
            guard key.count == EstateOpenPosture.keyByteCount else {
                throw StorageError.backendError(underlying: "keychain: refusing to store a key of \(key.count) bytes (expected \(EstateOpenPosture.keyByteCount))")
            }
            let item = Item(account: account, group: accessGroup)
            guard items[item] == nil else {
                throw StorageError.backendError(underlying: "keychain: an item already exists for this estate account")
            }
            items[item] = key
        }
    }

    /// Delete from the named group, or all groups when none is named.
    func deleteKey(account: String, accessGroup: String?) throws {
        lock.withLock {
            if let accessGroup {
                items.removeValue(forKey: Item(account: account, group: accessGroup))
            } else {
                items = items.filter { $0.key.account != account }
            }
        }
    }

    /// Count an account's items across all groups.
    func itemCount(account: String) -> Int {
        lock.withLock { items.keys.filter { $0.account == account }.count }
    }
}
