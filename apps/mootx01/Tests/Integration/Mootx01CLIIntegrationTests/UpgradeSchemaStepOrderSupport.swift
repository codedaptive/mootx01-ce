// UpgradeSchemaStepOrderSupport.swift
//
// Setup for UpgradeSchemaStepOrderTests: builds each row's estate shape in a real SQLite
// file, registers it in a scratch catalog with a plaintext manifest, and collects the
// operations the schema step reports.

#if os(macOS)
import Foundation
import Synchronization
import Testing
@_spi(Testing) import GeniusLocusKit
import LocusKit
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
@testable import MootInstallerCore
@testable import mootx01

extension UpgradeSchemaStepOrderTests {
    /// The operations the step reported, in order.
    final class OperationLog: Sendable {
        let operations = Mutex<[Operation]>([])
        func append(_ operation: Operation) { operations.withLock { $0.append(operation) } }
        var recorded: [Operation] { operations.withLock { $0 } }
    }

    struct RawSQLFailure: Error, CustomStringConvertible {
        let description: String
    }

    static let estateName = "ordered"

    private static var reserve12FixtureURL: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent() // Mootx01CLIIntegrationTests
            .deletingLastPathComponent() // Integration
            .deletingLastPathComponent() // Tests
            .deletingLastPathComponent() // mootx01
            .deletingLastPathComponent() // apps
            .deletingLastPathComponent() // repository root
            .appendingPathComponent("packages/kits/PersistenceKit/Tests/Conformance/historical_reserve12.flat.sqlite")
    }

    /// Opens `url` read-write (creating it) on a raw handle, runs `sql`, and closes it.
    private static func rawExecute(_ url: URL, _ sql: String) throws {
        var db: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        defer { sqlite3_close(db) }
        guard rc == SQLITE_OK, let handle = db else {
            throw RawSQLFailure(description: "sqlite3_open_v2 returned \(rc)")
        }
        guard sqlite3_exec(handle, sql, nil, nil, nil) == SQLITE_OK else {
            throw RawSQLFailure(description: String(cString: sqlite3_errmsg(handle)))
        }
    }

    /// Provisions a current GeniusLocusKit estate at `url`.
    private static func provisionHealthyEstate(at url: URL) async throws {
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: url))
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)))
        do {
            let kit = GeniusLocusKit()
            let handle = try await kit.provision(
                newDatabase: newDatabase,
                storage: storage,
                owner: OwnerCredentials(ownerIdentifier: "upgrade-schema-step-order"),
                params: EstateProvisionParams(estateName: "upgrade-schema-step-order", kind: .glk,
                    zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                    syncMode: .none, lifetime: .ephemeral),
                embeddingModels: [.deterministic],
                now: testNow)
            try await kit.close(handle)
            await storage.close()
        } catch {
            await storage.close()
            throw error
        }
    }

    private static func build(_ shape: Shape, at url: URL) async throws {
        switch shape {
        case .reserve12Fixture:
            try FileManager.default.copyItem(at: reserve12FixtureURL, to: url)
        case .healthyCurrent:
            try await provisionHealthyEstate(at: url)
        case .ledgerLoweredTo23:
            try await provisionHealthyEstate(at: url)
            try rawExecute(url, "UPDATE _storagekit_migrations SET version = 23 WHERE kit_id = '\(LocusKitSchema.kitID)'")
        case .ledgerOnlyAt18:
            try rawExecute(url, """
                CREATE TABLE _storagekit_migrations (kit_id TEXT PRIMARY KEY, version INTEGER NOT NULL);
                INSERT INTO _storagekit_migrations (kit_id, version) VALUES ('\(LocusKitSchema.kitID)', 18);
                """)
        }
    }

    /// Registers an sqlite estate named `estateName` of `shape` in a scratch catalog under a
    /// temporary directory, bound for `body`'s task tree
    /// (`EstateCatalog.$scopedConfigurationDirectory`), runs `body` with its record and home,
    /// then removes the directory.
    static func withRegisteredEstate(_ shape: Shape,
                                     _ body: (EstateRecord, URL) async throws -> Void) async throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("upgrade-schema-step-order-\(UUID().uuidString)", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let config = root.appendingPathComponent("config", isDirectory: true)
        let home = root.appendingPathComponent("home", isDirectory: true)
        let directory = root.appendingPathComponent("estates/\(estateName)", isDirectory: true)
        for folder in [config, home, directory] {
            try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        }
        try await EstateCatalog.$scopedConfigurationDirectory.withValue(config) {
            var catalog = try EstateCatalog.open()
            try catalog.register(name: estateName, directory: directory, backend: .sqlite)
            let record = EstateRecord(name: estateName, directory: directory, backend: .sqlite)
            try EstateCatalog.writeManifest(EstateManifest(name: record.name,
                schemaVersion: GeniusLocusKitSchema.version, formatVersion: .current,
                encryption: .plaintext, created: "2026-10-26T00:00:00Z"), to: record)
            try await build(shape, at: record.databaseURL)
            try await body(record, home)
        }
    }
}
#endif
