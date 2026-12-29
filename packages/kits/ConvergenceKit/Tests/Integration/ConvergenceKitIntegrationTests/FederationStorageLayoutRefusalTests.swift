import Foundation
import Testing
import ConvergenceKit
@testable import ConvergenceKitFederation
import PersistenceKit
import PersistenceKitSQLite

@Suite struct FederationStorageLayoutRefusalTests {
    @Test(arguments: [false, true])
    func enableRefusesOldLayout(removeRow: Bool) async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let storage = try await oldLayoutStorage(at: directory, removeRow: removeRow, cloudKit: false)
        let engine = FederationSyncEngine()
        let manifest = SyncManifest(kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "test", tables: [])

        await expectLayoutRefusal { try await engine.enable(manifest: manifest, storage: storage) }
        let retainedStorage = await engine.stateActor.storage
        let retainedManifest = await engine.stateActor.manifest
        let isEnabled = await engine.stateActor.isEnabled
        #expect(retainedStorage == nil && retainedManifest == nil && !isEnabled)
        await storage.close()
    }

    @Test(arguments: [false, true])
    func attachRefusesOldLayout(removeRow: Bool) async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let storage = try await oldLayoutStorage(at: directory, removeRow: removeRow, cloudKit: true)

        await expectLayoutRefusal {
            _ = try await FederationStateActor.attachCloudKitSideSchemaUncached(storage: storage)
        }
        await storage.close()
    }

    private func oldLayoutStorage(at directory: URL, removeRow: Bool, cloudKit: Bool) async throws -> SQLiteStorage {
        let url = directory.appendingPathComponent("estate.sqlite")
        let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0))
        let storage = try SQLiteStorage(configuration: configuration)
        try await storage.migrate(to: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id")], primaryKey: ["id"])
        ]))
        if cloudKit { try await CKSideSchema.ensure(storage: storage) }
        try #require(try await storage.currentSchemaVersion(for: "persistence-kit-layout") == 1)
        await storage.close()

        let sql = removeRow
            ? "DELETE FROM _storagekit_migrations WHERE kit_id = 'persistence-kit-layout'"
            : "UPDATE _storagekit_migrations SET version = 0 WHERE kit_id = 'persistence-kit-layout'"
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/sqlite3")
        process.arguments = [url.path, sql]
        try process.run()
        process.waitUntilExit()
        try #require(process.terminationStatus == 0)
        return try SQLiteStorage(configuration: configuration)
    }

    private func expectLayoutRefusal(_ operation: () async throws -> Void) async {
        do {
            try await operation()
            Issue.record("Expected a storage layout refusal")
        } catch SyncError.schemaUpgradeRequired(let detail) {
            #expect(detail.contains("storage layout requires migration"))
            #expect(detail.contains("run mootx01 upgrade"))
        } catch {
            Issue.record("Expected SyncError.schemaUpgradeRequired, got \(error)")
        }
    }
}
