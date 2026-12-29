// KeychainKeyStoreCustodyTests+ExistingItem.swift
// KeychainKeyStoreCustodyTests: vector 5, an existing item is never refused for its directory.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import PersistenceKitSQLiteTestSupport

#if DEBUG

extension KeychainKeyStoreCustodyTests {

    // MARK: - Vector 5: an existing item is never refused for its directory

    /// With a key already in the item backend, `loadOrCreateKey(inDirectory:)` returns
    /// that key even though the directory holds an encrypted estate: the scan
    /// runs only on the mint branch.
    @Test func loadOrCreateKeyReturnsExistingKeyDespiteEncryptedEstate() throws {
        let service = "persistencekit.test.db-key"
        let store = InMemoryDatabaseKeyStore(service: service)
        let dir = try makeKeyDirectory()
        defer { cleanUp(dir, service: service) }
        let existing = try store.createFirstKey()
        try write(encryptedManifest, named: "estate.json", in: dir)

        let got = try store.loadOrCreateKey(inDirectory: dir)
        #expect(got == existing, "an existing item is returned; the directory is not consulted")
    }

    /// With a key already in the item backend, `createFirstKey(inDirectory:)` throws
    /// `duplicateKey` even though the directory holds an encrypted estate: the
    /// duplicate refusal comes before the directory scan, and the existing key
    /// is left as it was.
    @Test func createFirstKeyWithExistingItemIsDuplicateDespiteEncryptedEstate() throws {
        let service = "persistencekit.test.db-key"
        let store = InMemoryDatabaseKeyStore(service: service)
        let dir = try makeKeyDirectory()
        defer { cleanUp(dir, service: service) }
        let existing = try store.createFirstKey()
        try write(encryptedManifest, named: "estate.json", in: dir)

        do {
            _ = try store.createFirstKey(inDirectory: dir)
            Issue.record("createFirstKey(inDirectory:) must not mint over an existing item")
        } catch StorageError.duplicateKey(table: let table, key: let key) {
            #expect(table == "keychain")
            #expect(key == store.account)
        } catch {
            Issue.record("expected StorageError.duplicateKey, got \(error)")
        }
        #expect(try store.loadKey() == existing, "the refused create left the key as it was")
    }
}
#endif
