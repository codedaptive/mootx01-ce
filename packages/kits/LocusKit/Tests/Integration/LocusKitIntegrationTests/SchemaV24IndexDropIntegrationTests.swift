import LocusKitSchemaMigrations
import PersistenceKitSchemaMigrations
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import SQLite3
import Testing

@Suite("Locus v24 index-drop integration")
struct SchemaV24IndexDropIntegrationTests {
    @Test("Locus ladder + SQLite: populated file23 reopens25, drops only old indices and preserves every row")
    func sqlite23Reopens25DroppingOnlyLegacyIndicesAndPreservingRows() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent("locus-v24-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let outcome: Result<Void, any Error>
        do {
            let url = directory.appendingPathComponent("estate.sqlite")
            var beforeRows: Rows = [:]
            try await withStorage(try sqlite(url)) { storage in
                try await storage.open(schema: schema23)
                try await seed(storage)
                #expect(try await storage.currentSchemaVersion(for: "LocusKit") == 23)
                beforeRows = try await snapshot(storage)
                try requirePopulated(beforeRows)
            }
            for sql in legacyDDL(prefix: "") { _ = try sqliteSQL(url, sql, read: false) }
            let beforeNames = try sqliteCatalog(url)
            requireBefore(beforeNames)
            try await withStorage(try sqlite(url)) { storage in
                let report = try await upgradeLocusKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission(),
                    resolveForeignKey: LocusKitSchemaUpgradeLadderTests.Resolver())
                #expect(report.hopsApplied == [24, 25])
                #expect(try await storage.currentSchemaVersion(for: "LocusKit") == 25)
                let afterRows = try await snapshot(storage)
                try requirePopulated(afterRows)
                #expect(afterRows == beforeRows)
                requireAfter(try sqliteCatalog(url), before: beforeNames)
            }
            outcome = .success(())
        } catch { outcome = .failure(error) }
        try FileManager.default.removeItem(at: directory)
        try outcome.get()
    }

    @Test("Locus ladder + live PostgreSQL: schema23 drops only old indices, preserving its rows", .freshPostgreSQLDatabase)
    func livePostgreSQL23DropsOnlyLegacyIndicesAndPreservesRows() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        var beforeRows: Rows = [:]
        try await withStorage(postgres(url)) { storage in
            try await storage.open(schema: schema23)
            try await seed(storage)
            #expect(try await storage.currentSchemaVersion(for: "LocusKit") == 23)
            beforeRows = try await snapshot(storage)
            try requirePopulated(beforeRows)
        }
        for sql in legacyDDL(prefix: "moot.") { _ = try await PostgreSQLTestDatabase.strings(sql, in: url) }
        let beforeNames = Set(try await PostgreSQLTestDatabase.strings(Self.postgresCatalog, in: url))
        requireBefore(beforeNames)
        try await withStorage(postgres(url)) { storage in
            let report = try await upgradeLocusKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission(),
                resolveForeignKey: LocusKitSchemaUpgradeLadderTests.Resolver())
            #expect(report.hopsApplied == [24, 25])
            #expect(try await storage.currentSchemaVersion(for: "LocusKit") == 25)
            let afterRows = try await snapshot(storage)
            try requirePopulated(afterRows)
            #expect(afterRows == beforeRows)
            let afterNames = Set(try await PostgreSQLTestDatabase.strings(Self.postgresCatalog, in: url))
            requireAfter(afterNames, before: beforeNames)
        }
    }

    @Test("Locus ladder + live PostgreSQL: fresh estate creates v25 with absent legacy indices", .freshPostgreSQLDatabase)
    func livePostgreSQLFreshEstateCreates25WithAbsentLegacyIndices() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        let initialNames = try await PostgreSQLTestDatabase.strings(Self.postgresCatalog, in: url)
        #expect(initialNames.isEmpty)
        try await withStorage(postgres(url)) { storage in
            try await LocusKitSchema.openCurrent(storage)
            #expect(try await storage.currentSchemaVersion(for: "LocusKit") == 25)
            let names = Set(try await PostgreSQLTestDatabase.strings(Self.postgresCatalog, in: url))
            requireAfter(names)
            try await seed(storage)
            try requirePopulated(try await snapshot(storage))
        }
    }
}
