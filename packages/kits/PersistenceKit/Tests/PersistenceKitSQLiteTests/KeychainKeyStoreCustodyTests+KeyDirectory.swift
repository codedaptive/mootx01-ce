// KeychainKeyStoreCustodyTests+KeyDirectory.swift
// KeychainKeyStoreCustodyTests: vectors 4 and 6, a missing and an unreadable key directory.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import PersistenceKitSQLiteTestSupport

#if DEBUG

extension KeychainKeyStoreCustodyTests {

    // MARK: - Vector 4: a key directory that does not exist mints a key

    /// A directory that does not exist holds no estate, so the scan returns nil
    /// and the first key is minted.
    @Test func createFirstKeyMintsWhenKeyDirectoryDoesNotExist() throws {
        let service = "persistencekit.test.db-key"
        let store = InMemoryDatabaseKeyStore(service: service)
        let dir = uniqueDirectoryURL()
        defer { cleanUp(dir, service: service) }

        let minted = try store.createFirstKey(inDirectory: dir)
        #expect(minted.count == KeychainKeyStore.keyByteCount)
        #expect(try store.loadKey() == minted, "loadKey returns the key the mint made")
    }

    /// The same mint from `loadOrCreateKey(inDirectory:)` for a missing directory.
    @Test func loadOrCreateKeyMintsWhenKeyDirectoryDoesNotExist() throws {
        let service = "persistencekit.test.db-key"
        let store = InMemoryDatabaseKeyStore(service: service)
        let dir = uniqueDirectoryURL()
        defer { cleanUp(dir, service: service) }

        let minted = try store.loadOrCreateKey(inDirectory: dir)
        #expect(minted.count == KeychainKeyStore.keyByteCount)
        #expect(try store.loadKey() == minted, "loadKey returns the key the mint made")
    }

    // MARK: - Vector 6: an unreadable key directory fails visibly

    /// A directory the process cannot list makes the scan throw. The mint is
    /// refused with `backendUnavailable` naming the failed listing, and no
    /// item is created. The directory is made owner-unreadable, and
    /// `cleanUp` restores its permissions.
    @Test func createFirstKeyFailsVisiblyWhenKeyDirectoryIsUnreadable() throws {
        let service = "persistencekit.test.db-key"
        let store = InMemoryDatabaseKeyStore(service: service)
        let dir = try makeKeyDirectory()
        defer { cleanUp(dir, service: service) }
        try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: dir.path)

        let reason = try #require(backendUnavailableReason({ try store.createFirstKey(inDirectory: dir) }))
        #expect(reason.contains("list the key directory"), "the failed listing is named: \(reason)")
        expectNoKeyWasMinted(store)
    }

    /// The same visible failure from `loadOrCreateKey(inDirectory:)` on the mint
    /// branch: an unreadable directory is never treated as "no estate here".
    @Test func loadOrCreateKeyFailsVisiblyWhenKeyDirectoryIsUnreadable() throws {
        let service = "persistencekit.test.db-key"
        let store = InMemoryDatabaseKeyStore(service: service)
        let dir = try makeKeyDirectory()
        defer { cleanUp(dir, service: service) }
        try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: dir.path)

        let reason = try #require(backendUnavailableReason({ try store.loadOrCreateKey(inDirectory: dir) }))
        #expect(reason.contains("list the key directory"), "the failed listing is named: \(reason)")
        expectNoKeyWasMinted(store)
    }
}
#endif
