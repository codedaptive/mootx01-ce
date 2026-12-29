import Foundation
import Testing
import ConvergenceKit
@testable import ConvergenceKitFederation
import PersistenceKit
import PersistenceKitInMemory

@Suite struct FederationSchemaUpgradeRequiredTests {
    @Test(arguments: ["older", "unledgered", "newer"])
    func enableRefusesIncompatibleSchema(scenario: String) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let current = FederationStateActor.fedSyncSchemaDeclaration
        let declaration: SchemaDeclaration
        switch scenario {
        case "older":
            declaration = SchemaDeclaration(
                kitID: "ConvergenceKitFederation", version: 7,
                tables: current.tables.filter { $0.name != "_fed_outbound_fence" }
            )
        case "unledgered":
            declaration = SchemaDeclaration(
                kitID: "OtherKit", version: 1,
                tables: [try #require(current.tables.first { $0.name == "_fed_sync_meta" })]
            )
        default:
            declaration = SchemaDeclaration(kitID: "ConvergenceKitFederation", version: 9, tables: current.tables)
        }
        try await storage.migrate(to: declaration)
        let engine = FederationSyncEngine()
        let manifest = SyncManifest(kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "test", tables: [])

        do {
            try await engine.enable(manifest: manifest, storage: storage)
            Issue.record("Expected schema refusal")
        } catch SyncError.schemaUpgradeRequired(let detail) {
            #expect(scenario != "newer")
            #expect(detail == "ensure _fed_sync_meta: frozen schema requires migration: ConvergenceKitFederation; run mootx01 upgrade")
        } catch SyncError.schemaNewerThanBuild(let detail) {
            #expect(scenario == "newer")
            #expect(detail == "ensure _fed_sync_meta: schemaMismatch(expected: 8, actual: 9)")
            #expect(!detail.contains("mootx01 upgrade"))
        } catch {
            Issue.record("Unexpected error: \(error)")
        }
        #expect(await !engine.stateActor.isEnabled)
    }
}
