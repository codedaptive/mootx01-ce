// MootManagerStoreSecurityTests.swift
//
// The stats store directory's permissions.

import Testing
import Foundation
import IntellectusLib
import ObserverSink
import PersistenceKit
import PersistenceKitSQLite
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - Stats store directory security

struct MootManagerStoreSecurityTests {

    @Test("start() creates the stats store directory with 0700 permissions on POSIX")
    func storeDirectoryIsOwnerOnly() async throws {
        // The stats store directory must not be world- or group-readable so that
        // other local users cannot access SQLite WAL/SHM files.
        // createDirectory uses [.posixPermissions: 0o700].
        let storeURL = managerTempStoreURL()
        let manager = MootManager(config: ManagerConfig(storeURL: storeURL))
        try await manager.start()
        defer { Task { await manager.stop() } }

        let dir = storeURL.deletingLastPathComponent()
        let attrs = try FileManager.default.attributesOfItem(atPath: dir.path)
        let mode = (attrs[.posixPermissions] as? Int) ?? -1
        // Mask to the standard rwxrwxrwx bits (9 bits) and assert owner-only (0o700).
        #expect(mode & 0o777 == 0o700,
                "stats store directory must have 0700 permissions; got \(String(mode, radix: 8))")
    }

    @Test("start() refuses a v6 stats store with the run mootx01 upgrade line")
    func startRefusesV6StoreWithUpgradeLine() async throws {
        let storeURL = managerTempStoreURL()
        try FileManager.default.createDirectory(at: storeURL.deletingLastPathComponent(), withIntermediateDirectories: true)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: storeURL, busyTimeout: 5.0)
        ))
        try await storage.open(schema: SchemaDeclaration(kitID: "ObserverSink", version: 6, tables: []))
        await storage.close()

        let manager = MootManager(config: ManagerConfig(storeURL: storeURL))
        do {
            try await manager.start()
            Issue.record("start() must refuse the v6 store")
        } catch {
            #expect((error as? ObserverSinkError) == .migrationRequired(stored: 6, required: 7))
            #expect(FatalLine.line(context: "cannot open store", detail: String(describing: error), paths: []) ==
                "moot-mgr: cannot open store: ObserverSink stats store schema version 6 is below 7; run mootx01 upgrade")
        }
        await #expect(throws: ManagerError.notStarted) {
            try await manager.isMonitoring()
        }
    }
}
