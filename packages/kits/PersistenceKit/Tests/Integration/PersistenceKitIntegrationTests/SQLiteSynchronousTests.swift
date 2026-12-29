import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

@Suite(.persistenceScratchDirectory)
struct SQLiteSynchronousTests {
    private let schema = SchemaDeclaration(
        kitID: "SQLiteSynchronousTests", version: 1,
        tables: [TableDeclaration(name: "markers", columns: [.text("id")], primaryKey: ["id"])])

    @Test(arguments: [(SQLiteSynchronous?.none, Int64(1)), (.some(.full), 2)])
    func ordinaryOpen(level: SQLiteSynchronous?, expected: Int64) async throws {
        let dir = try PersistenceScratchDirectory.directory("synchronous-open-\(expected)")
        let url = dir.appendingPathComponent("estate.sqlite")
        let config: EstateConfiguration
        if let level {
            config = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url), sqliteSynchronous: level)
            #expect(config.sqliteSynchronous == .full)
        } else {
            config = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url))
            #expect(config.sqliteSynchronous == .normal)
        }
        let storage = try SQLiteStorage(configuration: config)
        #expect(try await storage.backend.pragmaInt64("synchronous") == expected)
        #if canImport(Darwin)
        if level == .full {
            #expect(try await storage.backend.pragmaInt64("fullfsync") == 1)
        }
        #endif
        await storage.close()
    }

    @Test func admissionThenActivation() async throws {
        let dir = try PersistenceScratchDirectory.directory("synchronous-admission")
        let config = EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite")),
            sqliteSynchronous: .full)
        let initial = try SQLiteStorage(configuration: config)
        try await initial.open(schema: schema)
        await initial.close()

        let admitted = try #require(try SQLiteStorage.admit(configuration: config))
        try await admitted.activate()
        #expect(try await admitted.backend.pragmaInt64("synchronous") == 2)
        #if canImport(Darwin)
        #expect(try await admitted.backend.pragmaInt64("fullfsync") == 1)
        #endif
        await admitted.close()
    }

    @Test func shardCreate() throws {
        let dir = try PersistenceScratchDirectory.directory("synchronous-shard")
        let url = dir.appendingPathComponent("shard.sqlite")
        let shard = try SQLiteShard(url: url, configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url), sqliteSynchronous: .full))
        defer { shard.close() }
        let statement = try shard.connection.prepare("PRAGMA synchronous")
        defer { statement.finalize() }
        try #require(try statement.step())
        #expect(statement.columnInt64(0) == 2)
    }

    @Test func maintenanceReopen() async throws {
        let dir = try PersistenceScratchDirectory.directory("synchronous-maintenance")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite")),
            sqliteSynchronous: .full))
        try await storage.open(schema: schema)
        let report = try await storage.performMaintenance()
        #expect(report.performed)
        #expect(try await storage.backend.pragmaInt64("synchronous") == 2)
        await storage.close()
    }

    @Test func relaxedBulkWritesRestoresFull() async throws {
        let dir = try PersistenceScratchDirectory.directory("synchronous-bulk")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite")),
            sqliteSynchronous: .full))
        try await storage.open(schema: schema)
        let inside = try await storage.withBulkWrites(options: BulkWriteOptions(relaxesDurability: true)) {
            try await storage.synchronousLevel()
        }
        #expect(inside == 0)
        #expect(try await storage.synchronousLevel() == 2)
        await storage.close()
    }
}
