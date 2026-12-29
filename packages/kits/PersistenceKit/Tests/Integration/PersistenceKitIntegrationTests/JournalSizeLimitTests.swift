import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

@Suite(.persistenceScratchDirectory)
struct JournalSizeLimitTests {
    private static let schema = SchemaDeclaration(
        kitID: "JournalSizeLimit", version: 1,
        tables: [TableDeclaration(name: "markers", columns: [.text("id")], primaryKey: ["id"])])

    private func configuration(_ name: String) throws -> EstateConfiguration {
        let dir = try PersistenceScratchDirectory.directory("journal-limit-\(name)")
        return EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5))
    }

    @Test func aNewStorageSetsTheJournalSizeLimit() async throws {
        let storage = try SQLiteStorage(configuration: configuration("new"))
        #expect(try await storage.backend.pragmaInt64("journal_size_limit") == 67_108_864)
        await storage.close()
    }

    @Test func anAdmittedStorageRunsNoSetupUntilActivate() async throws {
        let config = try configuration("admit")
        let original = try SQLiteStorage(configuration: config)
        try await original.open(schema: Self.schema)
        await original.close()

        let admitted = try #require(try SQLiteStorage.admit(configuration: config))
        #expect(try await admitted.backend.pragmaInt64("journal_size_limit") == -1)
        try await admitted.activate()
        #expect(try await admitted.backend.pragmaInt64("journal_size_limit") == 67_108_864)
        await admitted.close()
    }

    @Test func theLimitSurvivesABulkWriteBracket() async throws {
        let storage = try SQLiteStorage(configuration: configuration("bulk"))
        try await storage.open(schema: Self.schema)
        try await storage.withBulkWrites {
            _ = try await storage.rowStore.insert(table: "markers", values: ["id": .text("one")])
            #expect(try await storage.backend.pragmaInt64("journal_size_limit") == 67_108_864)
        }
        #expect(try await storage.rowStore.count(table: "markers", where: nil) == 1)
        #expect(try await storage.backend.pragmaInt64("journal_size_limit") == 67_108_864)
        await storage.close()
    }

    @Test func theLimitSurvivesADeferredCheckpointBracket() async throws {
        let storage = try SQLiteStorage(configuration: configuration("deferred"))
        try await storage.open(schema: Self.schema)
        try await storage.withDeferredCheckpoints(walPages: 2_000) {
            let limit = try await storage.backend.pragmaInt64("journal_size_limit")
            #expect(limit == 67_108_864)
        }
        #expect(try await storage.backend.pragmaInt64("journal_size_limit") == 67_108_864)
        await storage.close()
    }

    @Test func theLimitIsSetAgainAfterMaintenanceReopens() async throws {
        let storage = try SQLiteStorage(configuration: configuration("maintenance"))
        try await storage.open(schema: Self.schema)
        let report = try await storage.performMaintenance()
        try #require(report.performed)
        #expect(try await storage.backend.pragmaInt64("journal_size_limit") == 67_108_864)
        await storage.close()
    }

    @Test func aMergeShardSetsTheJournalSizeLimit() throws {
        let config = try configuration("shard")
        let dir = try PersistenceScratchDirectory.directory("journal-limit-shard-file")
        let shard = try SQLiteShard(url: dir.appendingPathComponent("shard.sqlite"), configuration: config)
        let statement = try shard.connection.prepare("PRAGMA journal_size_limit")
        defer { statement.finalize(); shard.close() }
        try #require(try statement.step())
        #expect(statement.columnInt64(0) == 67_108_864)
    }
}
