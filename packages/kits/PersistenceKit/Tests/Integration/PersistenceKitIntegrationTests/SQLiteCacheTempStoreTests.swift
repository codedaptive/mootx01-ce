import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

@Suite(.persistenceScratchDirectory)
struct SQLiteCacheTempStoreTests {
    private let schema = SchemaDeclaration(
        kitID: "CacheTempStoreTests", version: 1,
        tables: [TableDeclaration(name: "markers", columns: [.text("id")], primaryKey: ["id"])])

    @Test(arguments: [-8192, 1234])
    func ordinaryOpenAppliesBothOptions(cacheSize: Int) async throws {
        let dir = try PersistenceScratchDirectory.directory("cache-open-\(cacheSize)")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite")),
            sqliteCacheSize: cacheSize, sqliteTempStore: .memory))
        #expect(try await storage.backend.pragmaInt64("cache_size") == Int64(cacheSize))
        #expect(try await storage.backend.pragmaInt64("temp_store") == 2)
        await storage.close()
    }

    @Test func ordinaryOpenUsesSQLiteDefaults() async throws {
        let dir = try PersistenceScratchDirectory.directory("cache-defaults")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"))))
        #expect(try await storage.backend.pragmaInt64("cache_size") == -2000)
        #expect(try await storage.backend.pragmaInt64("temp_store") == 0)
        await storage.close()
    }

    @Test func admissionDefersOptionsUntilActivation() async throws {
        let dir = try PersistenceScratchDirectory.directory("cache-admission")
        let config = EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite")),
            sqliteCacheSize: -8192, sqliteTempStore: .memory)
        let initial = try SQLiteStorage(configuration: config)
        try await initial.open(schema: schema)
        await initial.close()

        let admitted = try #require(try SQLiteStorage.admit(configuration: config))
        #expect(try await admitted.backend.pragmaInt64("cache_size") == -2000)
        #expect(try await admitted.backend.pragmaInt64("temp_store") == 0)
        try await admitted.activate()
        #expect(try await admitted.backend.pragmaInt64("cache_size") == -8192)
        #expect(try await admitted.backend.pragmaInt64("temp_store") == 2)
        await admitted.close()
    }

    @Test func maintenanceReopenAppliesBothOptions() async throws {
        let dir = try PersistenceScratchDirectory.directory("cache-maintenance")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite")),
            sqliteCacheSize: 1234, sqliteTempStore: .memory))
        try await storage.open(schema: schema)
        let report = try await storage.performMaintenance()
        #expect(report.performed)
        #expect(try await storage.backend.pragmaInt64("cache_size") == 1234)
        #expect(try await storage.backend.pragmaInt64("temp_store") == 2)
        await storage.close()
    }

    @Test func shardAppliesBothOptions() throws {
        let dir = try PersistenceScratchDirectory.directory("cache-shard")
        let url = dir.appendingPathComponent("shard.sqlite")
        let shard = try SQLiteShard(url: url, configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url),
            sqliteCacheSize: -8192, sqliteTempStore: .memory))
        defer { shard.close() }
        let cache = try shard.connection.prepare("PRAGMA cache_size")
        defer { cache.finalize() }
        try #require(try cache.step())
        #expect(cache.columnInt64(0) == -8192)
        let temp = try shard.connection.prepare("PRAGMA temp_store")
        defer { temp.finalize() }
        try #require(try temp.step())
        #expect(temp.columnInt64(0) == 2)
    }

    @Test func cacheOnlyLeavesTempStoreDefault() async throws {
        let dir = try PersistenceScratchDirectory.directory("cache-only")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite")),
            sqliteCacheSize: 1234))
        #expect(try await storage.backend.pragmaInt64("cache_size") == 1234)
        #expect(try await storage.backend.pragmaInt64("temp_store") == 0)
        await storage.close()
    }

    @Test func tempStoreOnlyLeavesCacheDefault() async throws {
        let dir = try PersistenceScratchDirectory.directory("temp-only")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite")),
            sqliteTempStore: .memory))
        #expect(try await storage.backend.pragmaInt64("cache_size") == -2000)
        #expect(try await storage.backend.pragmaInt64("temp_store") == 2)
        await storage.close()
    }

    @Test func geometryReopenAppliesBothOptions() async throws {
        let dir = try PersistenceScratchDirectory.directory("cache-geometry")
        let url = dir.appendingPathComponent("estate.sqlite")
        var handle: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        try #require(rc == SQLITE_OK)
        let db = try #require(handle)
        var reserve: Int32 = 12
        let reserveRC = sqlite3_file_control(db, nil, SQLITE_FCNTL_RESERVE_BYTES, &reserve)
        try #require(reserveRC == SQLITE_OK)
        let createRC = sqlite3_exec(db, "CREATE TABLE fixture (id TEXT)", nil, nil, nil)
        try #require(createRC == SQLITE_OK)
        try #require(sqlite3_close(db) == SQLITE_OK)

        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url),
            sqliteCacheSize: -8192, sqliteTempStore: .memory))
        let report = try await storage.normalizeGeometry()
        try #require(report.normalized)
        #expect(try await storage.backend.pragmaInt64("cache_size") == -8192)
        #expect(try await storage.backend.pragmaInt64("temp_store") == 2)
        await storage.close()
    }
}
