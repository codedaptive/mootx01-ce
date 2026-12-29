import PersistenceKitSchemaMigrations
@testable import LocusKitSchemaMigrations
import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

extension KGFactIdentityBackfillTests {

    @Test("a schema-10 estate gains the identity columns and its rows migrate")
    func v10EstateGainsColumnsAndMigrates() async throws {
        let url = makeTempURL()

        let v10Storage = TestStorage.sqlite(url)
        try await v10Storage.open(schema: SchemaUpgradeTests.schema10)
        _ = try await v10Storage.rowStore.insert(
            table: "kg_facts",
            values: preKHRowValues(
                id: "f-host", subject: "fleet", predicate: "works_with",
                object: "skippy", sourceDrawerID: "mootx01"))
        await v10Storage.close()

        let storage = TestStorage.sqlite(url)
        let first = try await upgradeLocusKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission(),
            resolveForeignKey: MigrationResolver(resolve: Self.nullResolver))
        let report = try #require(first.identityBackfill)
        let second = try await upgradeLocusKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission(),
            resolveForeignKey: MigrationResolver(resolve: Self.nullResolver))
        #expect(second.identityBackfill == nil)
        #expect(second.hopsApplied.isEmpty)
        #expect(report.scanned == 1)
        #expect(report.hostIdentities == 1)
        #expect(report.unclassified == 0)

        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        let fact = try #require(try await store.getKGFact(id: "f-host"))
        #expect(fact.addedBy == "mootx01")
        #expect(fact.sourceDrawerID.isEmpty,
            "host identity must leave sourceDrawerID after the move")
        await storage.close()
    }

    private func preKHRowValues(
        id: String, subject: String, predicate: String, object: String,
        sourceDrawerID: String
    ) -> [String: TypedValue] {
        [
            "id": .text(id),
            "subject": .text(subject),
            "predicate": .text(predicate),
            "object": .text(object),
            "sourceDrawerID": .text(sourceDrawerID),
            "adjectiveBitmap": .bitmap(0),
            "operationalBitmap": .bitmap(0),
            "provenanceBitmap": .bitmap(0),
            "filedAt": .timestamp(t(1_700_000_000)),
        ]
    }
}
