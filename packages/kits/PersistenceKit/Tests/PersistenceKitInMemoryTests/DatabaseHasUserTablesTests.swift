import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing

struct DatabaseHasUserTablesInMemoryTests {
    enum State: Sendable { case fresh, ledgerOnly, datasetOnly }

    let storage: any Storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .inMemory))

    @Test(arguments: [(State.fresh, false), (.ledgerOnly, true), (.datasetOnly, true)])
    func detectsTables(state: State, expected: Bool) async throws {
        switch state {
        case .fresh:
            break
        case .ledgerOnly:
            try await storage.open(schema: SchemaDeclaration(
                kitID: "tx", version: 1, tables: [], indices: [], migrations: []))
        case .datasetOnly:
            try await storage.datasetStore.createDataset(
                id: UUID(), schema: DatasetSchema(columns: [.text("v")]), indexes: [])
        }
        #expect(try await storage.databaseHasUserTables() == expected)
    }

    @Test func defaultIsFeatureGated() async {
        let wrapper: any Storage = DefaultsOnlyStorage(wrapping: storage)
        await #expect(throws: StorageError.featureGated(feature: "databaseHasUserTables")) {
            try await wrapper.databaseHasUserTables()
        }
    }
}
