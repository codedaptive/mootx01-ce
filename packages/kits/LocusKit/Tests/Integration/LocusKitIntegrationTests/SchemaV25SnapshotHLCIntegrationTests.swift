import LocusKitSchemaMigrations
import PersistenceKitSchemaMigrations
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitPostgreSQLTestSupport
import Testing

@Suite("Locus v25 snapshot HLC integration", .scratchDirectory)
struct SchemaV25SnapshotHLCIntegrationTests {
    @Test func sqlite24Reopens25AddingSnapshotHLCColumnsWithoutBackfill() async throws {
        let url = TestStorage.tempURL()
        let fixture = SchemaV24IndexDropIntegrationTests()
        try await fixture.withStorage(try fixture.sqlite(url)) { storage in
            try await storage.open(schema: schema24)
            #expect(try await storage.currentSchemaVersion(for: "LocusKit") == 24)
        }
        await #expect(throws: StorageError.constraintViolation(detail: "frozen schema is incomplete: snapshot_registry")) {
            try await fixture.withStorage(try fixture.sqlite(url)) { storage in
                try await storage.openExisting(schema: futureSchema(version: 24))
            }
        }
        for sql in inserts { _ = try fixture.sqliteSQL(url, sql, read: false) }
        let before = try fixture.sqliteSQL(url, rowsSQL, read: true)
        #expect(before.count == 3)
        #expect(try fixture.sqliteSQL(url, expectedRowsSQL, read: true) == ["a", "b", "c"])
        try await fixture.withStorage(try fixture.sqlite(url)) { storage in
            let report = try await upgradeLocusKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission(),
                resolveForeignKey: LocusKitSchemaUpgradeLadderTests.Resolver())
            #expect(report.hopsApplied == [25])
            #expect(try await storage.currentSchemaVersion(for: "LocusKit") == 25)
            #expect(try fixture.sqliteSQL(url, rowsSQL, read: true) == before)
            #expect(try fixture.sqliteSQL(url, zerosSQL, read: true) == ["a", "b", "c"])
            #expect(try fixture.sqliteSQL(url, sqliteColumnsSQL, read: true) == sqliteColumns)
        }
        _ = try fixture.sqliteSQL(url, "UPDATE snapshot_registry SET physical_time = 1700000000123, logical_count = 7, node_id = 42 WHERE snapshot_id = 'c'", read: false)
        _ = try fixture.sqliteSQL(url, "UPDATE _storagekit_migrations SET version = 24 WHERE kit_id = 'LocusKit'", read: false)
        try #require(try fixture.sqliteSQL(url, "SELECT CAST(version AS TEXT) FROM _storagekit_migrations WHERE kit_id = 'LocusKit'", read: true) == ["24"])
        try await fixture.withStorage(try fixture.sqlite(url)) { storage in
            let report = try await upgradeLocusKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission(),
                resolveForeignKey: LocusKitSchemaUpgradeLadderTests.Resolver())
            #expect(report.hopsApplied == [25])
            #expect(try await storage.currentSchemaVersion(for: "LocusKit") == 25)
            #expect(try fixture.sqliteSQL(url, rowsSQL, read: true) == before)
            #expect(try fixture.sqliteSQL(url, "SELECT CAST(physical_time AS TEXT) || '|' || CAST(logical_count AS TEXT) || '|' || CAST(node_id AS TEXT) FROM snapshot_registry WHERE snapshot_id = 'c'", read: true) == ["1700000000123|7|42"])
            #expect(try fixture.sqliteSQL(url, zerosSQL, read: true) == ["a", "b"])
            #expect(try fixture.sqliteSQL(url, sqliteColumnsSQL, read: true) == sqliteColumns)
        }
        for schema in [LocusKitSchema.schema, futureSchema(version: 25)] {
            try await fixture.withStorage(try fixture.sqlite(url)) { storage in
                try await storage.openExisting(schema: schema)
            }
        }
    }

    @Test func sqliteFreshEstateHasSnapshotHLCColumnsAt25() async throws {
        let url = TestStorage.tempURL()
        let fixture = SchemaV24IndexDropIntegrationTests()
        try await fixture.withStorage(try fixture.sqlite(url)) { storage in
            try await LocusKitSchema.openCurrent(storage)
            #expect(try await storage.currentSchemaVersion(for: "LocusKit") == 25)
            #expect(try fixture.sqliteSQL(url, sqliteColumnsSQL, read: true) == sqliteColumns)
        }
        for schema in [LocusKitSchema.schema, futureSchema(version: 25)] {
            try await fixture.withStorage(try fixture.sqlite(url)) { storage in
                try await storage.openExisting(schema: schema)
            }
        }
    }

    @Test(.freshPostgreSQLDatabase)
    func livePostgreSQL24Reopens25AddingSnapshotHLCColumnsWithoutBackfill() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        let fixture = SchemaV24IndexDropIntegrationTests()
        try await fixture.withStorage(fixture.postgres(url)) { storage in
            try await storage.open(schema: schema24)
            #expect(try await storage.currentSchemaVersion(for: "LocusKit") == 24)
        }
        await #expect(throws: StorageError.constraintViolation(detail: "frozen schema is incomplete: snapshot_registry")) {
            try await fixture.withStorage(fixture.postgres(url)) { storage in
                try await storage.openExisting(schema: futureSchema(version: 24))
            }
        }
        for sql in inserts { _ = try await PostgreSQLTestDatabase.strings(postgresSQL(sql), in: url) }
        let before = try await PostgreSQLTestDatabase.strings(postgresSQL(rowsSQL), in: url)
        #expect(before.count == 3)
        #expect(try await PostgreSQLTestDatabase.strings(postgresSQL(expectedRowsSQL), in: url) == ["a", "b", "c"])
        try await fixture.withStorage(fixture.postgres(url)) { storage in
            let report = try await upgradeLocusKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission(),
                resolveForeignKey: LocusKitSchemaUpgradeLadderTests.Resolver())
            #expect(report.hopsApplied == [25])
            #expect(try await storage.currentSchemaVersion(for: "LocusKit") == 25)
            #expect(try await PostgreSQLTestDatabase.strings(postgresSQL(rowsSQL), in: url) == before)
            #expect(try await PostgreSQLTestDatabase.strings(postgresSQL(zerosSQL), in: url) == ["a", "b", "c"])
            #expect(try await PostgreSQLTestDatabase.strings(postgresColumnsSQL, in: url) == postgresColumns)
        }
        _ = try await PostgreSQLTestDatabase.strings(postgresSQL("UPDATE snapshot_registry SET physical_time = 1700000000123, logical_count = 7, node_id = 42 WHERE snapshot_id = 'c'"), in: url)
        _ = try await PostgreSQLTestDatabase.strings("UPDATE moot._storagekit_meta SET value = '24' WHERE key = 'schema_version:LocusKit'", in: url)
        try #require(try await PostgreSQLTestDatabase.strings("SELECT value FROM moot._storagekit_meta WHERE key = 'schema_version:LocusKit'", in: url) == ["24"])
        try await fixture.withStorage(fixture.postgres(url)) { storage in
            let report = try await upgradeLocusKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission(),
                resolveForeignKey: LocusKitSchemaUpgradeLadderTests.Resolver())
            #expect(report.hopsApplied == [25])
            #expect(try await storage.currentSchemaVersion(for: "LocusKit") == 25)
            #expect(try await PostgreSQLTestDatabase.strings(postgresSQL(rowsSQL), in: url) == before)
            #expect(try await PostgreSQLTestDatabase.strings(postgresSQL("SELECT CAST(physical_time AS TEXT) || '|' || CAST(logical_count AS TEXT) || '|' || CAST(node_id AS TEXT) FROM snapshot_registry WHERE snapshot_id = 'c'"), in: url) == ["1700000000123|7|42"])
            #expect(try await PostgreSQLTestDatabase.strings(postgresSQL(zerosSQL), in: url) == ["a", "b"])
            #expect(try await PostgreSQLTestDatabase.strings(postgresColumnsSQL, in: url) == postgresColumns)
        }
        for schema in [LocusKitSchema.schema, futureSchema(version: 25)] {
            try await fixture.withStorage(fixture.postgres(url)) { storage in
                try await storage.openExisting(schema: schema)
            }
        }
    }

    @Test(.freshPostgreSQLDatabase)
    func livePostgreSQLFreshEstateHasSnapshotHLCColumnsAt25() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        let fixture = SchemaV24IndexDropIntegrationTests()
        try await fixture.withStorage(fixture.postgres(url)) { storage in
            try await LocusKitSchema.openCurrent(storage)
            #expect(try await storage.currentSchemaVersion(for: "LocusKit") == 25)
            #expect(try await PostgreSQLTestDatabase.strings(postgresColumnsSQL, in: url) == postgresColumns)
        }
        for schema in [LocusKitSchema.schema, futureSchema(version: 25)] {
            try await fixture.withStorage(fixture.postgres(url)) { storage in
                try await storage.openExisting(schema: schema)
            }
        }
    }
}
