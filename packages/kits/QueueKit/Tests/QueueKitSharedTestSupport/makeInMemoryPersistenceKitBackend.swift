import Foundation
import PersistenceKit
import PersistenceKitInMemory
import QueueKit

public func makeInMemoryPersistenceKitBackend(
    claimGate: (any QueueClaimGate)? = nil
) async throws -> PersistenceKitBackend {
    let storage = InMemoryStorage(
        configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    try await PersistenceKitBackend.openSchema(on: storage)
    return PersistenceKitBackend(storage: storage, claimGate: claimGate)
}
