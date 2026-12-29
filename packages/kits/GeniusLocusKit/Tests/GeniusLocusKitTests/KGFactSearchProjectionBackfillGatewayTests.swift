import Foundation
import FactExtractionKit
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing

@Suite("KGFact search-projection backfill gateway", .scratchDirectory)
struct KGFactSearchProjectionBackfillGatewayTests {
    @Test("Gate C: gateway injects real FactSearchProjection symbols")
    func gateCSearchProjectionGateway() async throws {
        let url = TestScratch.directory
            .appendingPathComponent("glk-gateway-\(UUID().uuidString).sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url)))
        try await storage.open(schema: LocusKitSchema.schema)

        let drawerID = "d-gateway"
        let subject = "Jack"
        let predicate = "birthday"
        let object = "June"
        let filedAt = "2024-01-01T00:00:00Z"
        _ = try await storage.rowStore.insert(table: "drawers", values: [
            "id": .text(drawerID), "content": .text("Jack's birthday is in June."),
            "parent_node_id": .text("n1"), "addedBy": .text("test"),
            "filedAt": .text(filedAt), "eventTime": .text(filedAt), "embeddingModelID": .text("t1"),
            "provenance": .int(0), "adjectiveBitmap": .int(0),
            "operationalBitmap": .int(DrawerFeatureFlags.factsExtracted.rawValue),
            "lineageID": .text(""), "udcCode": .text(""),
        ])
        _ = try await storage.rowStore.insert(table: "kg_facts", values: [
            "id": .text("f-gateway"), "subject": .text(subject),
            "predicate": .text(predicate), "object": .text(object),
            "sourceDrawerID": .text(drawerID),
            "adjectiveBitmap": .int(0), "operationalBitmap": .int(0),
            "provenanceBitmap": .int(0), "filedAt": .text(filedAt),
            "addedBy": .text(""), "foreignSourceKey": .text(""), "foreignRecordID": .text(""),
            "evidenceQuote": .text(""), "sourceDigest": .text(""),
            "extractorProviderID": .text(""), "extractorModelID": .text(""),
            "extractorModelVersion": .text(""), "extractionSchemaVersion": .text(""),
            "searchProjection": .text(""), "searchProjectionVersion": .text(""),
        ])

        let rowsBefore = try await storage.rowStore.query(
            table: "kg_facts", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(rowsBefore.count == 1, "one fact before gateway")
        #expect(rowsBefore.first?["searchProjection"] == .some(.text("")),
                "searchProjection must be empty before the gateway runs")
        #expect(rowsBefore.first?["searchProjectionVersion"] == .some(.text("")),
                "searchProjectionVersion must be empty before the gateway runs")

        let report = try await KGFactSearchProjectionBackfillGateway.run(storage: storage, now: fixedReferenceTime)
        #expect(report.scanned == 1, "gateway must scan the one unprojected fact")
        #expect(report.updated == 1, "gateway must update the one unprojected fact")

        let rowsAfter = try await storage.rowStore.query(
            table: "kg_facts", where: nil, orderBy: [], limit: nil, offset: nil)
        let row = try #require(rowsAfter.first)
        let expectedProjection = FactSearchProjection.build(
            subject: subject, predicate: predicate, object: object, aliases: [])
        #expect(row["searchProjection"] == .some(.text(expectedProjection)),
                "searchProjection must equal FactSearchProjection.build(s,p,o,aliases:[])")
        #expect(row["searchProjectionVersion"] == .some(.text(FactSearchProjection.version)),
                "searchProjectionVersion must equal FactSearchProjection.version (the symbol)")

        await storage.close()
    }
}
