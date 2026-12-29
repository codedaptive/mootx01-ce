// KeychainKeyStoreCustodyTests.swift
//
// Directory-aware install-key custody tests exercise production
// KeychainKeyStore logic over an in-memory item backend via
// InMemoryDatabaseKeyStore. No Keychain item is read or written (R-326).
//
// The mint branch scans the key directory for an encrypted estate and refuses
// to mint over one or when the directory cannot be listed. An existing item
// takes precedence over the scan. The refusal wording is pinned in full.
// Each store owns its items, and each key directory lives in the test case's
// scratch directory provided by the .persistenceScratchDirectory trait.
//
// Swift-only: createFirstKeyPreservesSQLiteInitialisationRefusal and
// loadOrCreateKeyPreservesSQLiteInitialisationRefusal exercise the mint scan
// through EstateEncryption's TaskLocal seam. Swift reaches that seam through
// PersistenceKitSQLiteTestSupport. PersistenceKit's Rust `test-support` feature
// forwards EstateEncryption's `test-init-seam` and re-exports its seam. Rust's
// forwarding suite covers the public `sqlite_open_v2` gate, not these mint scans;
// these mint scans have no Rust twins.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import PersistenceKitSQLiteTestSupport

#if DEBUG

@Suite(.persistenceScratchDirectory)
struct KeychainKeyStoreCustodyTests {

    // MARK: - Vector 1: an encrypted estate manifest refuses the mint

    /// `estate.json` with a top-level `encryption` of "encrypted" refuses the
    /// first key. The fix-it names the manifest, no item is created,
    /// and `loadKey()` stays a hard stop.
    @Test func createFirstKeyRefusesOverEncryptedManifest() throws {
        let service = "persistencekit.test.db-key"
        let store = InMemoryDatabaseKeyStore(service: service)
        let dir = try makeKeyDirectory()
        defer { cleanUp(dir, service: service) }
        try write(encryptedManifest, named: "estate.json", in: dir)

        let reason = try #require(backendUnavailableReason({ try store.createFirstKey(inDirectory: dir) }))
        #expect(reason == refusal(store, estate: "estate.json", in: dir))
        expectNoKeyWasMinted(store)
    }

    /// The same refusal from `loadOrCreateKey(inDirectory:)` on the mint branch:
    /// no item exists, and the encrypted manifest blocks the mint.
    @Test func loadOrCreateKeyRefusesOverEncryptedManifest() throws {
        let service = "persistencekit.test.db-key"
        let store = InMemoryDatabaseKeyStore(service: service)
        let dir = try makeKeyDirectory()
        defer { cleanUp(dir, service: service) }
        try write(encryptedManifest, named: "estate.json", in: dir)

        let reason = try #require(backendUnavailableReason({ try store.loadOrCreateKey(inDirectory: dir) }))
        #expect(reason == refusal(store, estate: "estate.json", in: dir))
        expectNoKeyWasMinted(store)
    }

    /// A valid manifest reaches the scan's in-memory SQLite open. The failed
    /// initialisation must remain typed rather than becoming backendUnavailable.
    @Test func createFirstKeyPreservesSQLiteInitialisationRefusal() throws {
        let service = "persistencekit.test.db-key"
        let store = InMemoryDatabaseKeyStore(service: service)
        let dir = try makeKeyDirectory()
        defer { cleanUp(dir, service: service) }
        try write(encryptedManifest, named: "estate.json", in: dir)
        let seam = SQLiteInitializeOverride { 21 }

        withSQLiteInitializeOverride(seam) {
            do {
                _ = try store.createFirstKey(inDirectory: dir)
                Issue.record("the mint returned a key despite failed SQLite initialisation")
            } catch {
                #expect((error as? StorageError) == .sqliteInitializeFailed(rc: 21), "thrown: \(error)")
            }
        }
        #expect(seam.initialiserRuns == 1, "the manifest scan did not reach the SQLite open")
        #expect(try Data(contentsOf: dir.appendingPathComponent("estate.json")) == encryptedManifest)
        expectNoKeyWasMinted(store)
    }

    /// The load-or-create mint branch must preserve the same refusal as first
    /// creation; it cannot treat a failed manifest check as an empty directory.
    @Test func loadOrCreateKeyPreservesSQLiteInitialisationRefusal() throws {
        let service = "persistencekit.test.db-key"
        let store = InMemoryDatabaseKeyStore(service: service)
        let dir = try makeKeyDirectory()
        defer { cleanUp(dir, service: service) }
        try write(encryptedManifest, named: "estate.json", in: dir)
        let seam = SQLiteInitializeOverride { 21 }

        withSQLiteInitializeOverride(seam) {
            do {
                _ = try store.loadOrCreateKey(inDirectory: dir)
                Issue.record("the mint returned a key despite failed SQLite initialisation")
            } catch {
                #expect((error as? StorageError) == .sqliteInitializeFailed(rc: 21), "thrown: \(error)")
            }
        }
        #expect(seam.initialiserRuns == 1, "the manifest scan did not reach the SQLite open")
        #expect(try Data(contentsOf: dir.appendingPathComponent("estate.json")) == encryptedManifest)
        expectNoKeyWasMinted(store)
    }

    // MARK: - Vector 2: an encrypted estate database file refuses the mint

    /// A `*.sqlite` file whose first 16 bytes are not the SQLite magic is
    /// ciphertext. It refuses the first key and the fix-it names the file.
    @Test func createFirstKeyRefusesOverEncryptedDatabaseFile() throws {
        let service = "persistencekit.test.db-key"
        let store = InMemoryDatabaseKeyStore(service: service)
        let dir = try makeKeyDirectory()
        defer { cleanUp(dir, service: service) }
        try write(ciphertextDatabase(), named: "a.sqlite", in: dir)

        let reason = try #require(backendUnavailableReason({ try store.createFirstKey(inDirectory: dir) }))
        #expect(reason == refusal(store, estate: "a.sqlite", in: dir))
        expectNoKeyWasMinted(store)
    }

    /// The same refusal from `loadOrCreateKey(inDirectory:)` on the mint branch.
    @Test func loadOrCreateKeyRefusesOverEncryptedDatabaseFile() throws {
        let service = "persistencekit.test.db-key"
        let store = InMemoryDatabaseKeyStore(service: service)
        let dir = try makeKeyDirectory()
        defer { cleanUp(dir, service: service) }
        try write(ciphertextDatabase(), named: "a.sqlite", in: dir)

        let reason = try #require(backendUnavailableReason({ try store.loadOrCreateKey(inDirectory: dir) }))
        #expect(reason == refusal(store, estate: "a.sqlite", in: dir))
        expectNoKeyWasMinted(store)
    }

    // MARK: - Vector 3: a plaintext estate mints a key

    /// A plaintext `p.sqlite` and a `plaintext` manifest block nothing, so the
    /// first key is minted: 32 bytes, and `loadKey()` returns those same bytes.
    @Test func createFirstKeyMintsOverPlaintextEstate() throws {
        let service = "persistencekit.test.db-key"
        let store = InMemoryDatabaseKeyStore(service: service)
        let dir = try makeKeyDirectory()
        defer { cleanUp(dir, service: service) }
        try write(plaintextDatabase(), named: "p.sqlite", in: dir)
        try write(Data(#"{"encryption":"plaintext"}"#.utf8), named: "estate.json", in: dir)

        let minted = try store.createFirstKey(inDirectory: dir)
        #expect(minted.count == KeychainKeyStore.keyByteCount)
        #expect(try store.loadKey() == minted, "loadKey returns the key the mint made")
    }

    /// The same mint from `loadOrCreateKey(inDirectory:)` over a plaintext estate.
    @Test func loadOrCreateKeyMintsOverPlaintextEstate() throws {
        let service = "persistencekit.test.db-key"
        let store = InMemoryDatabaseKeyStore(service: service)
        let dir = try makeKeyDirectory()
        defer { cleanUp(dir, service: service) }
        try write(plaintextDatabase(), named: "p.sqlite", in: dir)
        try write(Data(#"{"encryption":"plaintext"}"#.utf8), named: "estate.json", in: dir)

        let minted = try store.loadOrCreateKey(inDirectory: dir)
        #expect(minted.count == KeychainKeyStore.keyByteCount)
        #expect(try store.loadKey() == minted, "loadKey returns the key the mint made")
    }
}
#endif
