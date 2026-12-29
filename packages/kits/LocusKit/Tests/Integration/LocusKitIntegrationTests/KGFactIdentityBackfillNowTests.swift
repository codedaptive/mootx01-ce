import LocusKitSchemaMigrations
import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKitSQLite
import Testing
@testable import LocusKit

@Suite(.scratchDirectory)
struct KGFactIdentityBackfillNowTests {
    @Test(arguments: ["created_at", "last_modified"])
    func freshUpgradeLeavesManifestCreationToOpen(key: String) async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let report = try await upgradeLocusKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission(),
            resolveForeignKey: LocusKitSchemaUpgradeLadderTests.Resolver())
        #expect(report.identityBackfill == nil)
        #expect(try await storage.hasNoTables())
        let store = try await DrawerStore(storage: storage, now: Date(timeIntervalSince1970: 1_790_000_000))
        #expect(try await store.getMeta(key: key) == "2026-09-21T14:13:20.000Z")
        await storage.close()
    }
}
