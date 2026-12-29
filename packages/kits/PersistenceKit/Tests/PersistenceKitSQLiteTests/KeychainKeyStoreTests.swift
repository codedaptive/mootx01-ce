// KeychainKeyStoreTests.swift
//
// Round-trip and idempotency for production KeychainKeyStore logic over an
// in-memory item backend via InMemoryDatabaseKeyStore. No Keychain item is read
// or written (R-326).

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport

#if DEBUG

struct KeychainKeyStoreTests {

    /// loadOrCreateKey returns a 32-byte key and is idempotent: a second call
    /// returns the identical key from the same in-memory store.
    @Test func loadOrCreateIsIdempotentAndCorrectLength() throws {
        let service = "persistencekit.test.db-key"
        let store = InMemoryDatabaseKeyStore(service: service)

        let k1 = try store.loadOrCreateKey()
        #expect(k1.count == KeychainKeyStore.keyByteCount)
        let k2 = try store.loadOrCreateKey()
        #expect(k2 == k1, "loadOrCreateKey must return the same key on repeat")
    }

    /// The per-estate account is stable for one estate path and distinct across
    /// estates, and is invariant to lexical path differences (so the opener and
    /// the disposer agree even if one passes an unnormalized path).
    @Test func estateAccountIsStableAndPerEstate() {
        let a = URL(fileURLWithPath: "/tmp/m/databases/work/estate.sqlite")
        let b = URL(fileURLWithPath: "/tmp/m/databases/play/estate.sqlite")
        #expect(KeychainKeyStore.estateAccount(for: a) == KeychainKeyStore.estateAccount(for: a))
        #expect(KeychainKeyStore.estateAccount(for: a) != KeychainKeyStore.estateAccount(for: b),
                "distinct estates derive distinct accounts")
        let aUnnormalized = URL(fileURLWithPath: "/tmp/m/databases/work/../work/estate.sqlite")
        #expect(KeychainKeyStore.estateAccount(for: aUnnormalized) == KeychainKeyStore.estateAccount(for: a),
                "standardized path → same account regardless of lexical form")
    }

    /// loadExistingKey returns nil for a key that has never been minted, and
    /// leaves the in-memory item count unchanged — the no-mint contract.
    @Test func loadExistingKeyReturnsNilAndDoesNotMint() throws {
        let service = "persistencekit.test.db-key"
        let store = InMemoryDatabaseKeyStore(service: service)

        let before = store.items.count(service: service)
        let result = try store.loadExistingKey()
        let after = store.items.count(service: service)

        #expect(result == nil, "loadExistingKey must return nil for an absent key")
        #expect(after == before, "loadExistingKey must not create a Keychain item")
    }

    /// loadExistingKey returns the identical key that loadOrCreateKey minted.
    @Test func loadExistingKeyReturnsKeyAfterMint() throws {
        let service = "persistencekit.test.db-key"
        let store = InMemoryDatabaseKeyStore(service: service)

        let minted = try store.loadOrCreateKey()
        let loaded = try store.loadExistingKey()
        #expect(loaded == minted, "loadExistingKey must return the existing key after mint")
    }

    /// A query without an access group can read an item stored under a named group.
    @Test func loadExistingKeyWithoutAccessGroupReturnsGroupedItem() throws {
        let items = InMemoryDatabaseKeyStore.Items()
        let grouped = InMemoryDatabaseKeyStore(
            service: "persistencekit.test.db-key", accessGroup: "test.shared", items: items
        )
        let key = Data(repeating: 0x42, count: KeychainKeyStore.keyByteCount)
        grouped.plantItem(key)
        let ungrouped = InMemoryDatabaseKeyStore(service: grouped.service, items: items)

        #expect(try ungrouped.loadExistingKey() == key,
                "omitting the access group must match an item under a named group")
    }

    @Test func deleteWithoutAccessGroupRemovesTheItemUnderEveryGroup() throws {
        let items = InMemoryDatabaseKeyStore.Items()
        let service = "delete.target"
        let ungrouped = InMemoryDatabaseKeyStore(service: service, items: items)
        let groupA = InMemoryDatabaseKeyStore(service: service, accessGroup: "group.a", items: items)
        let groupB = InMemoryDatabaseKeyStore(service: service, accessGroup: "group.b", items: items)
        let otherAccount = InMemoryDatabaseKeyStore(service: service, account: "other", items: items)
        let otherService = InMemoryDatabaseKeyStore(service: "delete.other", items: items)
        ungrouped.plantItem(Data(repeating: 0x11, count: 32))
        groupA.plantItem(Data(repeating: 0x22, count: 32))
        groupB.plantItem(Data(repeating: 0x33, count: 32))
        otherAccount.plantItem(Data(repeating: 0x44, count: 32))
        otherService.plantItem(Data(repeating: 0x55, count: 32))
        #expect(items.count(service: service) == 4)
        #expect(items.count(service: "delete.other") == 1)

        try ungrouped.deleteKey()

        #expect(items.count(service: service) == 1)
        #expect(items.count(service: "delete.other") == 1)
        #expect(try ungrouped.loadExistingKey() == nil)
        #expect(try groupA.loadExistingKey() == nil)
        #expect(try groupB.loadExistingKey() == nil)
        #expect(try otherAccount.loadExistingKey() == Data(repeating: 0x44, count: 32))
        #expect(try otherService.loadExistingKey() == Data(repeating: 0x55, count: 32))
    }

    @Test func namedGroupQueryDoesNotMatchAnotherGroupsItem() throws {
        let items = InMemoryDatabaseKeyStore.Items()
        let groupA = InMemoryDatabaseKeyStore(service: "query.target", accessGroup: "group.a", items: items)
        let groupB = InMemoryDatabaseKeyStore(service: "query.target", accessGroup: "group.b", items: items)
        groupA.plantItem(Data(repeating: 0x42, count: 32))

        #expect(try groupB.loadExistingKey() == nil)
        do {
            _ = try groupB.loadKey()
            Issue.record("a different access group must not return the item")
        } catch StorageError.backendUnavailable(let reason) {
            #expect(reason.contains("is not in the Keychain"))
        }
    }

    @Test func omittedGroupQueryPrefersTheDefaultItemThenTheLexicallyFirstGroup() throws {
        let items = InMemoryDatabaseKeyStore.Items()
        let ungrouped = InMemoryDatabaseKeyStore(service: "order.target", items: items)
        let groupA = InMemoryDatabaseKeyStore(service: "order.target", accessGroup: "group.a", items: items)
        let groupB = InMemoryDatabaseKeyStore(service: "order.target", accessGroup: "group.b", items: items)
        groupB.plantItem(Data(repeating: 0xbb, count: 32))
        groupA.plantItem(Data(repeating: 0xaa, count: 32))
        ungrouped.plantItem(Data(repeating: 0xdd, count: 32))

        #expect(try ungrouped.loadExistingKey() == Data(repeating: 0xdd, count: 32))
        // With no default-group item present, the lexically first named group wins.
        let groupedItems = InMemoryDatabaseKeyStore.Items()
        InMemoryDatabaseKeyStore(service: "order.target", accessGroup: "group.b", items: groupedItems)
            .plantItem(Data(repeating: 0xbb, count: 32))
        InMemoryDatabaseKeyStore(service: "order.target", accessGroup: "group.a", items: groupedItems)
            .plantItem(Data(repeating: 0xaa, count: 32))
        let groupedQuery = InMemoryDatabaseKeyStore(service: "order.target", items: groupedItems)
        #expect(try groupedQuery.loadExistingKey() == Data(repeating: 0xaa, count: 32))
    }

    /// Per-estate keys are independent, stable, and disposable: each estate gets
    /// its own key; disposing one leaves the other intact; and a disposed estate
    /// mints a fresh key on the next load-or-create call.
    @Test func perEstateKeysAreIndependentAndDisposable() throws {
        let service = "persistencekit.test.db-key"
        let estateA = URL(fileURLWithPath: "/tmp/\(UUID().uuidString)/databases/a/estate.sqlite")
        let estateB = URL(fileURLWithPath: "/tmp/\(UUID().uuidString)/databases/b/estate.sqlite")
        let items = InMemoryDatabaseKeyStore.Items()
        let storeA = InMemoryDatabaseKeyStore(service: service, estateURL: estateA, items: items)
        let storeB = InMemoryDatabaseKeyStore(service: service, estateURL: estateB, items: items)

        let a1 = try storeA.loadOrCreateKey()
        let b1 = try storeB.loadOrCreateKey()
        #expect(a1.count == KeychainKeyStore.keyByteCount)
        #expect(a1 != b1, "distinct estates get distinct keys")
        #expect(try storeA.loadOrCreateKey() == a1, "a given estate's key is stable across opens")

        // Disposing A removes only A's key; B is untouched.
        try storeA.deleteKey()
        #expect(try storeB.loadOrCreateKey() == b1, "deleting one estate's key leaves another's intact")
        // deleteKey is idempotent: deleting an absent key is success.
        try storeA.deleteKey()
        // A regenerates a fresh, different key after disposal.
        let a2 = try storeA.loadOrCreateKey()
        #expect(a2 != a1, "after disposal, a new key is generated — the old key did not survive")
    }

    /// K-4, K-8: loadKey never creates. On an estate with no item it is a hard
    /// stop with the fix-it (not a nil, not a new key), and the item backend
    /// holds no new item afterwards.
    @Test func loadKeyNeverCreatesAndHardStopsOnAMissingKey() throws {
        let service = "persistencekit.test.db-key"
        let store = InMemoryDatabaseKeyStore(service: service)
        let before = store.items.count(service: service)
        do {
            _ = try store.loadKey()
            Issue.record("loadKey must not return a key that does not exist")
        } catch StorageError.backendUnavailable(let reason) {
            #expect(reason.contains("will not make a new key"), "the fix-it says no key is made: \(reason)")
        }
        let after = store.items.count(service: service)
        #expect(after == before, "loadKey must not create a Keychain item")
    }

    /// K-1, K-4: createFirstKey makes the key once; loadKey then returns it;
    /// a second createFirstKey refuses rather than replacing it.
    @Test func createFirstKeyCreatesOnceThenRefuses() throws {
        let service = "persistencekit.test.db-key"
        let store = InMemoryDatabaseKeyStore(service: service)
        let created = try store.createFirstKey()
        #expect(created.count == KeychainKeyStore.keyByteCount)
        #expect(try store.loadKey() == created, "loadKey returns the key createFirstKey made")
        #expect(throws: StorageError.duplicateKey(table: "keychain", key: store.account)) {
            _ = try store.createFirstKey()
        }
        #expect(try store.loadKey() == created, "the refused create left the key as it was")
    }

    /// A stored item that is not a 32-byte key is a hard stop for loadKey and
    /// is never replaced by createFirstKey.
    @Test func malformedItemHardStopsLoadAndIsNotReplaced() throws {
        let service = "persistencekit.test.db-key"
        let store = InMemoryDatabaseKeyStore(service: service)
        store.plantItem(Data([1, 2, 3]))
        #expect(throws: StorageError.self) { _ = try store.loadKey() }
        #expect(throws: StorageError.duplicateKey(table: "keychain", key: store.account)) {
            _ = try store.createFirstKey()
        }
    }

}
#endif
