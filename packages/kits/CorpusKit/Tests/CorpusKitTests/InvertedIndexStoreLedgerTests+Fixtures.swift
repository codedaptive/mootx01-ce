import Foundation
import PersistenceKit
import PersistenceKitInMemory
@testable import CorpusKit

extension InvertedIndexStoreLedgerTests {
    func memoryStorage() async throws -> InMemoryStorage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: InvertedIndexStore.schemaDeclaration)
        return storage
    }
}
