import Foundation
import LocusKitSchemaMigrations
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSchemaMigrations
import Testing

@Suite(.scratchDirectory)
struct SchemaUpgradeRollbackTests {
    @Test(arguments: ["InMemory", "SQLite"])
    func failedIdentityUpdateRollsBackVersion19(_ backend: String) async throws {
        let base: any Storage = if backend == "InMemory" {
            InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        } else {
            TestStorage.sqlite(TestStorage.tempURL())
        }
        try await base.open(schema: LocusKitSchemaUpgradeLadderTests().schema10)
        _ = try await base.rowStore.insert(table: "kg_facts", values: [
            "id": .text("f-host"), "subject": .text("sky"), "predicate": .text("is"), "object": .text("blue"),
            "sourceDrawerID": .text("mootx01"), "adjectiveBitmap": .bitmap(0), "operationalBitmap": .bitmap(0),
            "provenanceBitmap": .bitmap(0), "filedAt": .timestamp(TestInstant.now),
        ])
        await #expect(throws: IdentityUpdateFailure.self) {
            _ = try await upgradeLocusKitSchema(storage: FailingIdentityStorage(base: base),
                admission: mintSchemaUpgradeAdmission(), resolveForeignKey: LocusKitSchemaUpgradeLadderTests.Resolver())
        }
        #expect(try await base.currentSchemaVersion(for: "LocusKit") == 10)
        let row = try #require(try await base.rowStore.query(table: "kg_facts").first)
        #expect(row["id"] == .text("f-host"))
        #expect(row["sourceDrawerID"] == .text("mootx01"))
        #expect(row["addedBy"] == nil)
        await base.close()
    }
}
