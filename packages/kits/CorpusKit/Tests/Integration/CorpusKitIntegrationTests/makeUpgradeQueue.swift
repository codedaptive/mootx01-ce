import Foundation
import PersistenceKit
import PersistenceKitInMemory
import QueueKit

func makeUpgradeQueue() async throws -> QueueKit {
    let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    try await PersistenceKitBackend.openSchema(on: storage)
    return QueueKit(backend: PersistenceKitBackend(storage: storage))
}
