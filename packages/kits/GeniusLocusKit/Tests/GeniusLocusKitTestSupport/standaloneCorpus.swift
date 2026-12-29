import Foundation
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory

public func standaloneCorpus() async throws -> CorpusContentEngine {
    let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    return try await CorpusContentEngine(standaloneOn: storage, models: [.deterministic])
}
