import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

@Suite("SQLiteReadSnapshotActivateIntegrationTests", .persistenceScratchDirectory, .timeLimit(.minutes(1)))
struct SQLiteReadSnapshotActivateIntegrationTests: WithIndicesDroppedFixture {
    private static let markerSchema = SchemaDeclaration(kitID: "first_run", version: 1, tables: [
        TableDeclaration(name: "markers", columns: [.text("id"), .text("racer")], primaryKey: ["id"]),
    ])

    private static let legacyFixture = [
        "CREATE TABLE _storagekit_migrations (kit_id TEXT PRIMARY KEY, version INTEGER)",
        "INSERT INTO _storagekit_migrations VALUES ('legacy', 3)",
        "CREATE TABLE legacy (id TEXT PRIMARY KEY, body TEXT)",
        "INSERT INTO legacy VALUES ('row-1', 'hello legacy')",
    ]

    @Test(arguments: ["ordinary", "activated"])
    func readSnapshotAllowsActivateNoOp(_ phase: String) async throws {
        let url = PersistenceScratchDirectory.url("\(phase).sqlite")
        let storage: SQLiteStorage
        if phase == "ordinary" {
            storage = try SQLiteStorage(configuration: Self.configuration(url))
            try await storage.open(schema: Self.markerSchema)
        } else {
            FileManager.default.createFile(atPath: url.path, contents: nil)
            try Self.execute(Self.legacyFixture.joined(separator: ";"), at: url)
            storage = try #require(try SQLiteStorage.admit(configuration: Self.configuration(url)))
            try await storage.activate()
        }
        let error = try await storage.readSnapshot { _ in
            await thrownStorageError { try await storage.activate() }
        }
        #expect(error == nil, "\(phase): activate() inside a read snapshot must return the no-op")
        await storage.close()
    }

    private func thrownStorageError(_ body: () async throws -> Void) async -> StorageError? {
        do {
            try await body()
            return nil
        } catch let error as StorageError {
            return error
        } catch {
            Issue.record("expected a StorageError, got \(error)")
            return nil
        }
    }
}
