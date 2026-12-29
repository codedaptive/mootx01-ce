import Foundation
import Testing
import ConvergenceKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport
import PersistenceKit
import PersistenceKitInMemory

@Suite struct CloudKitSchemaUpgradeRequiredTests {
    @Test(arguments: ["older", "newer"])
    func enableRefusesIncompatibleSchema(scenario: String) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let current = CKSideSchema.declaration
        let declaration = scenario == "older"
            ? SchemaDeclaration(kitID: "ConvergenceKit", version: 10,
                                tables: current.tables.filter { $0.name != "_ck_outbound_fence" })
            : SchemaDeclaration(kitID: "ConvergenceKit", version: 12, tables: current.tables)
        try await storage.migrate(to: declaration)
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(FakeCloudKitDatabase())
        let manifest = SyncManifest(kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "test", tables: [])

        do {
            try await engine.enable(manifest: manifest, storage: storage)
            Issue.record("Expected schema refusal")
        } catch SyncError.schemaUpgradeRequired(let detail) {
            #expect(scenario == "older")
            #expect(detail == "ensure CloudKit side schema: frozen schema requires migration: ConvergenceKit; run mootx01 upgrade")
        } catch SyncError.schemaNewerThanBuild(let detail) {
            #expect(scenario == "newer")
            #expect(detail == "ensure CloudKit side schema: schemaMismatch(expected: 11, actual: 12)")
            #expect(!detail.contains("mootx01 upgrade"))
        } catch {
            Issue.record("Unexpected error: \(error)")
        }
        #expect(await !engine.stateActor.isEnabled)
    }
}
