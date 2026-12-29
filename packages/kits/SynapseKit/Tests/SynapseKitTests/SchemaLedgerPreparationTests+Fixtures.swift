import Foundation
import PersistenceKit
import PersistenceKitInMemory

func seedLedger(_ storage: any Storage, kitID: String, version: Int) async throws {
    try await storage.migrate(to: SchemaDeclaration(kitID: kitID, version: version, tables: []))
}

func version(_ storage: any Storage, _ kitID: String) async throws -> Int {
    try await storage.currentSchemaVersion(for: kitID)
}

func inMemory() -> InMemoryStorage {
    InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
}
