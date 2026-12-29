// EstateKeyTestSupport.swift
//
// Hosts and admins come from makeTestHost/makeTestAdmin over in-memory items and
// ephemeral identity keys: no enabled test reaches a Keychain (R-326, S-350).
// The scratch catalog used by host tests is removed on normal exit.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport
@testable import MootManager
@_spi(Testing) import GeniusLocusKit

// MARK: - In-memory custody

/// Share items across custody instances, using the account derived by custody (S-348).
func inMemoryKeyStoreFactory(_ items: InMemoryDatabaseKeyStore.Items) -> EstateKeyCustody.KeyStoreFactory {
    { service, keyDirectory in
        InMemoryDatabaseKeyStore(service: service, estateURL: keyDirectory, items: items)
    }
}

/// Create a test host with ephemeral identity keys and in-memory database-key custody.
func makeTestHost(
    config: ResidentHostConfig,
    items: InMemoryDatabaseKeyStore.Items = InMemoryDatabaseKeyStore.Items(),
    startInstant: Date = Date(),
    clock: @escaping @Sendable () -> Date = { Date() }
) -> ResidentHost {
    ResidentHost(
        config: config, startInstant: startInstant, clock: clock,
        lifetime: .ephemeral, keyStore: inMemoryKeyStoreFactory(items))
}

/// Create a test admin with ephemeral identity keys and in-memory database-key custody.
func makeTestAdmin(
    estatesDirectory: URL,
    cacheConfig: EstateCacheConfig = EstateAdmin.resolveCacheConfig(),
    postureSource: NewEstatePostureSource,
    keychainService: String,
    items: InMemoryDatabaseKeyStore.Items = InMemoryDatabaseKeyStore.Items()
) -> EstateAdmin {
    EstateAdmin(
        estatesDirectory: estatesDirectory, cacheConfig: cacheConfig,
        postureSource: postureSource, keychainService: keychainService,
        lifetime: .ephemeral, keyStore: inMemoryKeyStoreFactory(items))
}

// MARK: - Key service

/// Supply a configuration coordinate for in-memory items, never a Keychain service (R-326).
func testEstateKeyService(for estates: URL) -> String {
    "moot-mgr-unused-\(estates.lastPathComponent)"
}

// MARK: - Host start under a plaintext default estate

/// Starts `host`, resolving its posture from a default estate that says plaintext.
///
/// Use this with a host built from `postureSource: .defaultEstate`. The catalog is
/// scratch and reached through the task-scoped configuration directory. A host from
/// `makeTestHost` reads its database key only from shared in-memory items.
func startTestHost(_ host: ResidentHost) async throws {
    let directory = try plaintextDefaultConfigurationDirectory.get()
    try await EstateCatalog.$scopedConfigurationDirectory.withValue(directory) {
        try await host.start()
    }
}

/// A configuration directory whose catalog has one record, named `default`, with a
/// plaintext manifest. The posture read takes the record named `default` (S-222), so
/// the manifest is written to that record by name. Built once and shared: the
/// posture read never writes to it.
private let plaintextDefaultConfigurationDirectory: Result<URL, Error> = Result {
    let directory = FileManager.default.temporaryDirectory
        .appendingPathComponent("moot-mgr-plaintext-default-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    testEstateKeyRegistry.registerDirectory(directory)
    try EstateCatalog.$scopedConfigurationDirectory.withValue(directory) {
        let catalog = try EstateCatalog.create()
        guard let record = catalog.record(named: EstateCatalog.defaultName) else {
            throw ScratchCatalogError.noDefaultRecord
        }
        try EstateCatalog.writeManifest(
            EstateManifest(
                name: record.name,
                schemaVersion: GeniusLocusKitSchema.version,
                formatVersion: .current,
                encryption: .plaintext,
                created: "2026-10-28T00:00:00Z"),
            to: record)
    }
    return directory
}

/// A scratch catalog came back without the record named `default` that
/// `EstateCatalog.create()` makes.
private enum ScratchCatalogError: Error {
    case noDefaultRecord
}

// MARK: - Registry

/// Scratch directories and their removal at process exit.
private final class TestEstateKeyRegistry: @unchecked Sendable {
    private let lock = NSLock()
    private var directories: [URL] = []
    private var exitHandlerInstalled = false

    /// Record one scratch directory for removal, and install the exit handler once.
    func registerDirectory(_ directory: URL) {
        lock.lock()
        defer { lock.unlock() }
        directories.append(directory)
        installExitHandlerLocked()
    }

    /// Installs the exit handler on first use. The caller holds `lock`. `atexit`
    /// handlers run on a normal exit only, not when the process crashes or is killed.
    private func installExitHandlerLocked() {
        guard !exitHandlerInstalled else { return }
        exitHandlerInstalled = true
        // A C exit handler cannot capture, so it reaches the registry by its global.
        atexit { testEstateKeyRegistry.removeAll() }
    }

    /// Remove registered scratch directories on a best-effort basis.
    func removeAll() {
        lock.lock()
        let pendingDirectories = directories
        directories = []
        lock.unlock()
        for directory in pendingDirectories {
            try? FileManager.default.removeItem(at: directory)
        }
    }
}

/// The one registry. A global, so the exit handler can reach it.
private let testEstateKeyRegistry = TestEstateKeyRegistry()
