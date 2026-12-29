import PersistenceKitSchemaMigrations
@testable import LocusKitSchemaMigrations
import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

extension SchemaUpgradeTests {

    @Test("a populated schema-19 estate lands at the current version preserving data, applying extraction schema defaults and repairing the event time")
    func schema19LandsAtCurrent() async throws {
        let url = TestStorage.tempURL()
        let drawerID = "d-v19-1"
        let factID   = "f-v19-1"

        do {
            let stamp = TestStorage.sqlite(url)
            try await stamp.open(schema: Self.schema19)
            #expect(try await stamp.currentSchemaVersion(for: "LocusKit") == 19)
            _ = try await stamp.rowStore.insert(table: "drawers", values: [
                "id": .text(drawerID), "content": .text("v19 drawer"),
                "parent_node_id": .text("n1"), "addedBy": .text("test"),
                "filedAt": .text("2024-01-01T00:00:00Z"), "embeddingModelID": .text("t1"),
                "provenance": .int(0), "adjectiveBitmap": .int(0), "operationalBitmap": .int(0),
                "lineageID": .text(""), "udcCode": .text(""),
            ])
            _ = try await stamp.rowStore.insert(table: "kg_facts", values: [
                "id": .text(factID), "subject": .text("sky"), "predicate": .text("is"),
                "object": .text("blue"), "sourceDrawerID": .text(drawerID),
                "adjectiveBitmap": .int(0), "operationalBitmap": .int(0),
                "provenanceBitmap": .int(0), "filedAt": .text("2024-01-01T00:00:00Z"),
                "addedBy": .text(""), "foreignSourceKey": .text(""), "foreignRecordID": .text(""),
            ])
            #expect(try await stamp.rowStore.count(table: "drawers", where: nil) == 1)
            #expect(try await stamp.rowStore.count(table: "kg_facts", where: nil) == 1)
            await stamp.close()
        }
        #expect(LocusKitSchema.upgradePath(storedVersion: 19) == .upgrade(from: 19))

        let storage = TestStorage.sqlite(url)
        let upgrade = try await upgradeLocusKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission(),
            resolveForeignKey: MigrationResolver(resolve: KGFactIdentityBackfillTests.nullResolver))
        #expect(upgrade == LocusKitSchemaUpgradeReport(storedVersion: 19, reachedVersion: 25,
            hopsApplied: [20, 21, 22, 23, 24, 25], identityBackfill: nil))

        #expect(try await storage.currentSchemaVersion(for: "LocusKit") == LocusKitSchema.version)
        #expect(LocusKitSchema.version == 25)

        #expect(try await storage.rowStore.count(table: "drawers", where: nil) == 1)
        #expect(try await storage.rowStore.count(table: "kg_facts", where: nil) == 1)

        let factRows = try await storage.rowStore.query(
            table: "kg_facts", where: nil, orderBy: [], limit: nil, offset: nil)
        let row = try #require(factRows.first)
        #expect(row["id"] == .some(.text(factID)))
        #expect(row["evidenceQuote"] == .some(.text("")))
        #expect(row["sourceDigest"] == .some(.text("")))
        #expect(row["extractorProviderID"] == .some(.text("")))
        #expect(row["extractorModelID"] == .some(.text("")))
        #expect(row["extractorModelVersion"] == .some(.text("")))
        #expect(row["extractionSchemaVersion"] == .some(.text("")))
        #expect(row["searchProjection"] == .some(.text("")))
        #expect(row["searchProjectionVersion"] == .some(.text("")))
        #expect(row["evidenceStart"] == .some(.int(-1)))
        #expect(row["evidenceEnd"] == .some(.int(-1)))
        #expect(row["evidenceStartUTF8Byte"] == .some(.int(-1)))
        #expect(row["evidenceEndUTF8Byte"] == .some(.int(-1)))

        #expect(await columnsExist(storage, table: "fact_extractor_models", columns: ["recipe_id", "is_active"]))
        #expect(try await storage.rowStore.count(table: "fact_extractor_models", where: nil) == 0)

        #expect(row["predicate"] == .some(.text("is")))
        let drawerRows = try await storage.rowStore.query(
            table: "drawers", where: nil, orderBy: [], limit: nil, offset: nil)
        let drawerRow = try #require(drawerRows.first)
        #expect(drawerRow["eventTime"] == drawerRow["filedAt"], "\(drawerRow)")
        await #expect(throws: (any Error).self) {
            _ = try await storage.rowStore.insert(table: "drawers", values: [
                "id": .text("d-null-event-time"), "content": .text("refused"),
                "parent_node_id": .text("n1"), "addedBy": .text("test"),
                "filedAt": .text("2024-01-01T00:00:00Z"), "embeddingModelID": .text("t1"),
                "provenance": .int(0), "adjectiveBitmap": .int(0), "operationalBitmap": .int(0),
                "lineageID": .text(""), "udcCode": .text(""),
            ])
        }
        await storage.close()
    }

    @Test("a schema-20 estate with a dated row and an undated row lands at the current version: the undated row takes its creation time, the dated row is untouched")
    func schema20LandsAtCurrentRepairingEventTime() async throws {
        let url = TestStorage.tempURL()
        let schema20 = SchemaDeclaration(kitID: "LocusKit", version: 20, tables: Self.schema19.tables)
        do {
            let stamp = TestStorage.sqlite(url)
            try await stamp.open(schema: schema20)
            #expect(try await stamp.currentSchemaVersion(for: "LocusKit") == 20)
            for (id, eventTime) in [("d-dated", "2020-05-05T05:05:05Z"), ("d-undated", nil)] {
                var values: [String: TypedValue] = [
                    "id": .text(id), "content": .text("v20 drawer"),
                    "parent_node_id": .text("n1"), "addedBy": .text("test"),
                    "filedAt": .text("2024-01-01T00:00:00Z"), "embeddingModelID": .text("t1"),
                    "provenance": .int(0), "adjectiveBitmap": .int(0), "operationalBitmap": .int(0),
                    "lineageID": .text(""), "udcCode": .text(""),
                ]
                if let eventTime { values["eventTime"] = .text(eventTime) }
                _ = try await stamp.rowStore.insert(table: "drawers", values: values)
            }
            await stamp.close()
        }
        #expect(LocusKitSchema.upgradePath(storedVersion: 20) == .upgrade(from: 20))
        let storage = TestStorage.sqlite(url)
        let upgrade = try await upgradeLocusKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission(),
            resolveForeignKey: MigrationResolver(resolve: KGFactIdentityBackfillTests.nullResolver))
        #expect(upgrade == LocusKitSchemaUpgradeReport(storedVersion: 20, reachedVersion: 25,
            hopsApplied: [21, 22, 23, 24, 25], identityBackfill: nil))
        #expect(try await storage.currentSchemaVersion(for: "LocusKit") == 25)
        let rows = try await storage.rowStore.query(table: "drawers", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(rows.count == 2)
        let dated = try #require(rows.first { $0["id"] == .text("d-dated") })
        let undated = try #require(rows.first { $0["id"] == .text("d-undated") })
        #expect(dated["eventTime"] == .text("2020-05-05T05:05:05Z") || dated["eventTime"] == .timestamp(Date(timeIntervalSince1970: 1_588_655_105)), "\(dated)")
        #expect(undated["eventTime"] == undated["filedAt"], "\(undated)")
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        let loaded = try #require(try await store.getDrawer(id: "d-undated"))
        #expect(loaded.eventTime == loaded.filedAt)
        await storage.close()
    }
}
