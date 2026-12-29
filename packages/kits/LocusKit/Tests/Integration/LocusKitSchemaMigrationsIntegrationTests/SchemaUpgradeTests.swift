import PersistenceKitSchemaMigrations
@testable import LocusKitSchemaMigrations
import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

@Suite("Schema upgrade v10 → current", .scratchDirectory)
struct SchemaUpgradeTests {

    func columnsExist(_ storage: any Storage, table: String, columns: [String]) async -> Bool {
        do {
            var values: [String: TypedValue] = [:]
            for column in columns { values[column] = .null }
            _ = try await storage.rowStore.update(table: table, values: values, where: .isFalse)
            return true
        } catch {
            return false
        }
    }

    @Test("a schema-10 estate lands at the current version with only the surviving deltas")
    func schema10LandsAtCurrent() async throws {
        let url = TestStorage.tempURL()
        do {
            let stamp = TestStorage.sqlite(url)
            try await stamp.open(schema: Self.schema10)
            #expect(try await stamp.currentSchemaVersion(for: "LocusKit") == 10)
            await stamp.close()
        }
        let storage = TestStorage.sqlite(url)
        let upgrade = try await upgradeLocusKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission(),
            resolveForeignKey: MigrationResolver(resolve: KGFactIdentityBackfillTests.nullResolver))
        #expect(upgrade == LocusKitSchemaUpgradeReport(storedVersion: 10, reachedVersion: 25,
            hopsApplied: [19, 20, 21, 22, 23, 24, 25], identityBackfill: KGFactIdentityBackfillReport()))
        #expect(try await storage.currentSchemaVersion(for: "LocusKit") == LocusKitSchema.version)
        #expect(LocusKitSchema.version == 25)

        #expect(await columnsExist(storage, table: "encoder_models", columns: ["model_id", "is_active"]))
        #expect(await columnsExist(storage, table: "drawers", columns: ["ssc_facts"]))
        #expect(await columnsExist(storage, table: "fact_extractor_models", columns: ["recipe_id", "is_active"]))
        #expect(await columnsExist(storage, table: "kg_facts", columns: [
            "evidenceQuote", "evidenceStart", "evidenceEnd", "sourceDigest",
            "extractorProviderID", "extractorModelID", "searchProjection",
            "searchProjectionVersion",
        ]))
        #expect(await columnsExist(storage, table: "drawers", columns: ["subject", "subject_pipeline_version", "subject_at"]))
        #expect(await columnsExist(storage, table: "kg_facts", columns: ["addedBy", "foreignSourceKey", "foreignRecordID"]))
        #expect(await columnsExist(storage, table: "container_fingerprints", columns: ["operationalAND"]))
        #expect(await columnsExist(storage, table: "recall_trace", columns: ["door", "composition", "laneRanks"]))
        #expect(!(await columnsExist(storage, table: "drawers", columns: ["distilled"])), "distilled must not appear")
        #expect(!(await columnsExist(storage, table: "drawers", columns: ["distilled_source_digest"])))
        #expect(!(await columnsExist(storage, table: "drawers", columns: ["adornment"])))
        #expect(try await storage.tableExists("drawers"), "drawers must exist")
        #expect(try await storage.tableExists("adornments") == false, "adornments must not appear")
        #expect(try await storage.tableExists("adornment_minters") == false, "adornment_minters must not appear")

        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        let id = TestStorage.tid("after-upgrade")
        try await store.addDrawer(Drawer(id: id, content: "post-upgrade row",
                                         parentNodeId: TestStorage.tid("room-upgrade"),
                                         addedBy: "bilby", filedAt: Date(timeIntervalSince1970: 1_700_000_000),
                                         embeddingModelID: "test-v1", udcCode: "001"), now: TestInstant.now)
        let loaded = try #require(try await store.getDrawer(id: id))
        #expect(loaded.sscFacts == nil && !loaded.isSpanIndexed && !loaded.areFactsExtracted)
        await storage.close()
    }
}
