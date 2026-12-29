import PersistenceKitSchemaMigrations
@testable import LocusKitSchemaMigrations
import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

extension SchemaUpgradeTests {


    @Test("Gate A: search-projection backfill writes correct projection and is idempotent")
    func gateASearchProjectionBackfill() async throws {
        let url = TestStorage.tempURL()

        let testVersion = "test-sp-v1"
        let testBuild: @Sendable (String, String, String) -> String = { s, p, o in
            "\(s) | \(p) | \(o)"
        }

        let drawerID = "d-gate-a"
        let facts: [(id: String, subject: String, predicate: String, object: String)] = [
            ("f-gate-a-1", "sky",      "is",      "blue"),
            ("f-gate-a-2", "  sun  ",  "shines",  "bright"),
            ("f-gate-a-3", "rain",     "equals",  "rain"),
        ]

        do {
            let stamp = TestStorage.sqlite(url)
            try await stamp.open(schema: Self.schema19)
            _ = try await stamp.rowStore.insert(table: "drawers", values: [
                "id": .text(drawerID), "content": .text("gate-a drawer"),
                "parent_node_id": .text("n1"), "addedBy": .text("test"),
                "filedAt": .text("2024-01-01T00:00:00Z"), "embeddingModelID": .text("t1"),
                "provenance": .int(0), "adjectiveBitmap": .int(0), "operationalBitmap": .int(0),
                "lineageID": .text(""), "udcCode": .text(""),
            ])
            for fact in facts {
                _ = try await stamp.rowStore.insert(table: "kg_facts", values: [
                    "id": .text(fact.id), "subject": .text(fact.subject),
                    "predicate": .text(fact.predicate), "object": .text(fact.object),
                    "sourceDrawerID": .text(drawerID),
                    "adjectiveBitmap": .int(0), "operationalBitmap": .int(0),
                    "provenanceBitmap": .int(0), "filedAt": .text("2024-01-01T00:00:00Z"),
                    "addedBy": .text(""), "foreignSourceKey": .text(""), "foreignRecordID": .text(""),
                ])
            }
            await stamp.close()
        }

        let storage = TestStorage.sqlite(url)
        let upgrade = try await upgradeLocusKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission(),
            resolveForeignKey: MigrationResolver(resolve: KGFactIdentityBackfillTests.nullResolver))
        #expect(upgrade == LocusKitSchemaUpgradeReport(storedVersion: 19, reachedVersion: 25,
            hopsApplied: [20, 21, 22, 23, 24, 25], identityBackfill: nil))

        let rowsBefore = try await storage.rowStore.query(
            table: "kg_facts", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(rowsBefore.count == facts.count, "fact count before backfill")
        for row in rowsBefore {
            #expect(row["searchProjection"] == .some(.text("")), "projection empty before backfill")
            #expect(row["searchProjectionVersion"] == .some(.text("")), "version empty before backfill")
        }

        let report = try await KGFactSearchProjectionBackfill.run(
            storage: storage,
            buildProjection: testBuild,
            projectionVersion: testVersion,
            now: TestInstant.now
        )
        #expect(report.scanned == facts.count)
        #expect(report.updated == facts.count)

        let rowsAfter = try await storage.rowStore.query(
            table: "kg_facts", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(rowsAfter.count == facts.count, "fact count after backfill")
        func rowID(_ r: StorageRow) -> String {
            if case let .text(v) = r["id"] { return v }
            return ""
        }
        for (expected, row) in zip(
            facts.sorted(by: { $0.id < $1.id }),
            rowsAfter.sorted(by: { rowID($0) < rowID($1) })
        ) {
            let eid = expected.id
            let esub = expected.subject
            let epred = expected.predicate
            let eobj = expected.object
            let expectedProjection = testBuild(esub, epred, eobj)
            #expect(row["searchProjection"] == .some(.text(expectedProjection)),
                    "projection for \(eid)")
            #expect(row["searchProjectionVersion"] == .some(.text(testVersion)),
                    "version for \(eid)")
            #expect(row["subject"] == .some(.text(esub)), "subject unchanged \(eid)")
            #expect(row["predicate"] == .some(.text(epred)), "predicate unchanged \(eid)")
            #expect(row["object"] == .some(.text(eobj)), "object unchanged \(eid)")
        }

        let second = try await KGFactSearchProjectionBackfill.run(
            storage: storage,
            buildProjection: testBuild,
            projectionVersion: testVersion,
            now: TestInstant.now
        )
        #expect(second.scanned == 0, "second run must scan nothing")
        #expect(second.updated == 0, "second run must update nothing")

        let rowsAfterSecond = try await storage.rowStore.query(
            table: "kg_facts", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(rowsAfterSecond.count == facts.count, "fact count unchanged after second run")

        await storage.close()
    }
}
