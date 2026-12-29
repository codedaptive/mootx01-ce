// InMemoryDatabaseKeyStore.swift: over 150 lines because its one top-level public type, nested Items and ItemBackend share the fileprivate ItemKey.
#if DEBUG
import Foundation
import PersistenceKitSQLite
import Security
import Synchronization

fileprivate struct ItemKey: Hashable {
    let service: String
    let account: String
    let accessGroup: String?
}

/// Runs KeychainKeyStore's key, mint and directory-refusal logic over in-memory items.
/// No Keychain item is read or written; this type is available only in DEBUG builds.
public struct InMemoryDatabaseKeyStore: DatabaseKeyStore {
    /// Shared, synchronised storage keyed by exact service, account and optional access group.
    /// A lookup without a group matches any group, preferring the default item and
    /// then the lexically first group; deletion without a group removes all matches.
    public final class Items: Sendable {
        fileprivate let entries = Mutex<[ItemKey: Data]>([:])

        /// Creates empty item storage, independent of every other Items instance.
        public init() {}

        /// Counts every item under this exact service, across accounts and access groups.
        public func count(service: String) -> Int {
            entries.withLock { $0.keys.filter { $0.service == service }.count }
        }
    }

    /// The item storage used by this store; share it to model multiple callers.
    public let items: Items
    /// The exact service coordinate of this store's item.
    public let service: String
    /// The exact account coordinate of this store's item.
    public let account: String
    /// The exact optional access-group coordinate of this store's item.
    public let accessGroup: String?

    private let inner: KeychainKeyStore

    /// Creates a store over the supplied items, or new independent item storage.
    public init(
        service: String,
        account: String = "estate-db-key",
        accessGroup: String? = nil,
        items: Items = Items()
    ) {
        self.items = items
        self.service = service
        self.account = account
        self.accessGroup = accessGroup
        inner = KeychainKeyStore(
            service: service, account: account, accessGroup: accessGroup,
            backend: ItemBackend(items: items)
        )
    }

    /// Derives the account with KeychainKeyStore.estateAccount(for:) for this estate URL.
    public init(service: String, estateURL: URL, accessGroup: String? = nil, items: Items = Items()) {
        self.init(
            service: service, account: KeychainKeyStore.estateAccount(for: estateURL),
            accessGroup: accessGroup, items: items
        )
    }

    /// Loads the existing key using KeychainKeyStore's hard-stop errors without minting.
    public func loadKey() throws -> Data {
        try inner.loadKey()
    }

    /// Creates the first key, refusing an existing item with KeychainKeyStore's errors.
    public func createFirstKey() throws -> Data {
        try inner.createFirstKey()
    }

    /// Loads or mints a key using KeychainKeyStore's encrypted-estate directory refusal.
    public func loadOrCreateKey(inDirectory directory: URL) throws -> Data {
        try inner.loadOrCreateKey(inDirectory: directory)
    }

    /// Returns the existing key or nil without minting, through KeychainKeyStore.
    public func loadExistingKey() throws -> Data? {
        try inner.loadExistingKey()
    }

    /// Stores an existing key with KeychainKeyStore's length and duplicate checks.
    public func storeKey(_ key: Data) throws {
        try inner.storeKey(key)
    }

    /// Deletes this store's item idempotently, through KeychainKeyStore.
    public func deleteKey() throws {
        try inner.deleteKey()
    }

    /// Loads or mints a key without a directory scan, through KeychainKeyStore.
    public func loadOrCreateKey() throws -> Data {
        try inner.loadOrCreateKey()
    }

    /// Creates the first key using KeychainKeyStore's encrypted-estate directory refusal.
    public func createFirstKey(inDirectory directory: URL) throws -> Data {
        try inner.createFirstKey(inDirectory: directory)
    }

    /// Replaces this store's item with any bytes, including a malformed-length item.
    public func plantItem(_ bytes: Data) {
        items.entries.withLock {
            $0[ItemKey(service: service, account: account, accessGroup: accessGroup)] = bytes
        }
    }

    private struct ItemBackend: KeychainItemBackend {
        let items: Items

        func copyItem(service: String, account: String, accessGroup: String?) -> (status: OSStatus, data: Data?) {
            items.entries.withLock { entries in
                if let data = entries[ItemKey(service: service, account: account, accessGroup: accessGroup)] {
                    return (errSecSuccess, data)
                }
                guard accessGroup == nil else { return (errSecItemNotFound, nil) }
                // SecItem's match-limit-one query imposes no group ordering. Prefer
                // the default item above, then the lexically first group for repeatability.
                guard let match = entries.filter({ $0.key.service == service && $0.key.account == account })
                    .min(by: { ($0.key.accessGroup ?? "") < ($1.key.accessGroup ?? "") }) else {
                    return (errSecItemNotFound, nil)
                }
                return (errSecSuccess, match.value)
            }
        }

        func addItem(service: String, account: String, accessGroup: String?, data: Data) -> OSStatus {
            items.entries.withLock {
                let key = ItemKey(service: service, account: account, accessGroup: accessGroup)
                guard $0[key] == nil else { return errSecDuplicateItem }
                $0[key] = data
                return errSecSuccess
            }
        }

        func deleteItem(service: String, account: String, accessGroup: String?) -> OSStatus {
            items.entries.withLock { entries in
                // SecItemDelete removes every match; an omitted group is not a filter.
                let matches = entries.keys.filter {
                    $0.service == service && $0.account == account
                        && (accessGroup == nil || $0.accessGroup == accessGroup)
                }
                guard !matches.isEmpty else { return errSecItemNotFound }
                for key in matches { entries.removeValue(forKey: key) }
                return errSecSuccess
            }
        }
    }
}
#endif
