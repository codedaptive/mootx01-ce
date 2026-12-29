import CorpusKitSchemaMigrations
import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import SQLite3
import SynapseKit
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

@Suite("Shared-rows-retained partial index", .scratchDirectory)
struct SharedRowsRetainedIndexTests {
    @Test("T2: a fresh estate gets the index, with the predicate in its catalogue DDL")
    func freshEstateGetsIndex() async throws {
        let url = TestScratch.directory
            .appendingPathComponent("shared-rows-fresh-\(UUID().uuidString).sqlite3")
        try await migrateEstate(url, to: CorpusIndexStateStore.schemaDeclaration)

        let rows = try indexCatalogueRows(url, named: Self.sharedRowsIndexName)
        let row = try #require(rows.first, "no index named \(Self.sharedRowsIndexName) in sqlite_master")
        #expect(rows.count == 1, "index catalogue rows: \(rows)")
        #expect(row.type == "index")
        #expect(row.tableName == "corpus_index_state")
        #expect(row.sql?.contains("WHERE (\"operational_bitmap\" & 65537) = 65537") == true,
                "catalogue DDL: \(row.sql ?? "nil")")
    }

    @Test(arguments: [
        (CorpusIndexStateStore.schemaDeclaration, 4, 5),
        (CorpusSchemaLegacyProfiles.attached, 15, 17),
        (CorpusSchemaLegacyProfiles.standalone(passageIndexing: false), SharedRowsRetainedIndexTests.standaloneVersions.beforeIndex,
         SharedRowsRetainedIndexTests.standaloneVersions.current)
    ])
    func populatedEstateReceivesIndexOnMigrate(
        _ schema: SchemaDeclaration, _ beforeIndex: Int, _ version: Int
    ) async throws {
        let (url, rows) = try await preChangeEstate(schema, version: beforeIndex)
        #expect(try indexCatalogueRows(url, named: Self.sharedRowsIndexName).isEmpty)
        let storage = try openEstate(url)
        try await upgradeCorpusSchema(
            storage: storage, admission: mintSchemaUpgradeAdmission(), queue: makeUpgradeQueue(),
            models: [.deterministic], now: Date(timeIntervalSince1970: 1_700_000_000))
        #expect(try await storage.currentSchemaVersion(for: schema.kitID) == version)
        let store = CorpusIndexStateStore(storage: storage)
        for row in rows {
            let reread = try #require(try await store.state(for: row.contentID))
            #expect(reread.contentID == row.contentID)
            #expect(reread.operationalBitmap == row.operationalBitmap)
            #expect(reread.updatedAt == row.updatedAt)
        }
        await storage.close()
        let indices = try indexCatalogueRows(url, named: Self.sharedRowsIndexName)
        #expect(indices.count == 1)
        #expect(indices.first?.sql?.contains("WHERE (\"operational_bitmap\" & 65537) = 65537") == true)
    }

    @Test("T4: on SQLite the sweep's predicate plans through the index at mask 65537, not at mask 1")
    func sweepPredicatePlansThroughIndex() async throws {
        let (url, _) = try await preChangeEstate()
        try await migrateEstate(url, to: CorpusIndexStateStore.schemaDeclaration)
        let planAtMask = try sharedRowsPlan(url, bindings: [65537, 65537])
        #expect(planAtMask.contains { $0.contains(Self.sharedRowsIndexName) },
                "plan with mask 65537: \(planAtMask)")

        let control = try sharedRowsPlan(url, bindings: [1, 1])
        #expect(!control.contains { $0.contains(Self.sharedRowsIndexName) },
                "control plan with mask 1: \(control)")
    }

    @Test("T5: the sweep returns exactly the removed tombstones with bit 16, in id order")
    func sweepReturnsSharedRowsTombstones() async throws {
        let (url, _) = try await preChangeEstate()
        let storage = try openEstate(url)
        try await migrateSchema(
            of: storage, to: CorpusIndexStateStore.schemaDeclaration, admission: mintSchemaUpgradeAdmission())
        let ids = try await CorpusIndexStateStore(storage: storage).sharedRowsRetainedContentIDs()
        await storage.close()
        #expect(ids == ["c", "d"])
    }

    @Test("T6: the sweep's compiled predicate plans through the index at mask 65537")
    func compiledSweepPredicatePlansThroughIndex() async throws {
        let (url, _) = try await preChangeEstate()
        try await migrateEstate(url, to: CorpusIndexStateStore.schemaDeclaration)
        let compiled = try SQLitePredicateCompiler.compile(CorpusIndexStateStore.sharedRowsRetainedPredicate)
        let bindings = try compiled.bindings.map { value -> Int64 in
            switch value {
            case .int(let i), .bitmap(let i): return i
            default: throw RawProbeFailure(detail: "unexpected predicate binding \(value)")
            }
        }
        let plan = try queryPlan(
            url,
            sql: "EXPLAIN QUERY PLAN SELECT \"content_id\" FROM \"corpus_index_state\" WHERE " + compiled.sql,
            bindings: bindings)
        #expect(plan.contains { $0.contains(Self.sharedRowsIndexName) },
                "compiled predicate \(compiled.sql) bindings \(bindings), plan: \(plan)")
    }

    @Test func versionOneEstateMigratesAndGainsIndex() async throws {
        let url = TestScratch.directory
            .appendingPathComponent("shared-rows-v1-\(UUID().uuidString).sqlite3")
        let updatedAt = Date(timeIntervalSince1970: 1_700_000_000)
        let v1 = try openEstate(url)
        try await v1.migrate(to: Self.versionOneDeclaration)
        for id in ["a", "b", "c"] {
            _ = try await v1.rowStore.upsert(
                table: "corpus_index_state",
                values: [
                    "content_id": .text(id),
                    "revision": .int(1),
                    "digest": .text("digest-\(id)"),
                    "index_version": .int(2),
                    "applied_cursor": .null,
                    "updated_at": .timestamp(updatedAt),
                ],
                conflictColumns: ["content_id"])
        }
        #expect(try await v1.currentSchemaVersion(for: "CorpusKitIndexState") == 1)
        await v1.close()
        #expect(try indexCatalogueRows(url, named: Self.sharedRowsIndexName).isEmpty,
                "the v1 estate must not carry the index before the reopen")

        let storage = try openEstate(url)
        try await upgradeCorpusSchema(
            storage: storage, admission: mintSchemaUpgradeAdmission(), queue: makeUpgradeQueue(),
            models: [.deterministic], now: updatedAt)
        #expect(try await storage.currentSchemaVersion(for: "CorpusKitIndexState") == 5)
        let store = CorpusIndexStateStore(storage: storage)
        for id in ["a", "b", "c"] {
            let row = try #require(try await store.state(for: id), "row \(id) vanished on the v1 open")
            #expect(row.revision == 1)
            #expect(row.digest == "digest-\(id)")
            #expect(row.indexVersion == 2)
            #expect(row.updatedAt == updatedAt, "updated_at of \(id)")
            #expect(row.operationalBitmap == 0, "operational_bitmap of \(id)")
        }

        try await store.softRemove(contentID: "c", now: updatedAt, sharedRowsRetained: true)
        #expect(try await store.sharedRowsRetainedContentIDs() == ["c"])
        await storage.close()

        let indexRows = try indexCatalogueRows(url, named: Self.sharedRowsIndexName)
        #expect(indexRows.count == 1, "index catalogue rows after the v1 open: \(indexRows)")
        let plan = try sharedRowsPlan(url, bindings: [65537, 65537])
        #expect(plan.contains { $0.contains(Self.sharedRowsIndexName) }, "plan with mask 65537: \(plan)")
        let integrity = try withReadOnlyHandle(url) { db -> [String] in
            var stmt: OpaquePointer?
            guard sqlite3_prepare_v2(db, "PRAGMA integrity_check", -1, &stmt, nil) == SQLITE_OK else {
                throw RawProbeFailure(detail: String(cString: sqlite3_errmsg(db)))
            }
            defer { sqlite3_finalize(stmt) }
            var lines: [String] = []
            while sqlite3_step(stmt) == SQLITE_ROW { lines.append(columnText(stmt, 0) ?? "") }
            return lines
        }
        #expect(integrity == ["ok"], "integrity_check: \(integrity)")
    }
}
