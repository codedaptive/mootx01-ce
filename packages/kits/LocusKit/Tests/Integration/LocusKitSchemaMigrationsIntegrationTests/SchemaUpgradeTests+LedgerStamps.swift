import PersistenceKitSchemaMigrations
@testable import LocusKitSchemaMigrations
import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

extension SchemaUpgradeTests {

    @Test("a pre-release estate at 12 is refused by the runner, not stamped current")
    func schema12IsRefusedNotStamped() async throws {
        let url = TestStorage.tempURL()
        do {
            let beta = TestStorage.sqlite(url)
            try await beta.open(schema: SchemaDeclaration(kitID: "LocusKit", version: 12, tables: Self.schema10.tables))
            #expect(try await beta.currentSchemaVersion(for: "LocusKit") == 12)
            await beta.close()
        }
        let storage = TestStorage.sqlite(url)
        await #expect(throws: LocusKitError.notSupported("LocusKit schema 12 has no upgrade path")) {
            _ = try await upgradeLocusKitSchema(storage: storage, admission: mintSchemaUpgradeAdmission(),
                resolveForeignKey: MigrationResolver(resolve: KGFactIdentityBackfillTests.nullResolver))
        }
        #expect(try await storage.currentSchemaVersion(for: "LocusKit") == 12, "the ledger must not move")
        #expect(!(await columnsExist(storage, table: "drawers", columns: ["ssc_facts"])))
        await storage.close()
    }
}
