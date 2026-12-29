import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateTypes

extension GeniusLocusKit {
    func factCheckpoints(_ handle: EstateHandle) async throws -> QueueCheckpointStore {
        let (queue, _) = try await ensureDreamingQueue(for: handle)
        let checkpoints = try QueueCheckpointStore(queue: queue)
        if !matrixFrozenHandles.contains(handle), let configuration = storages[handle]?.configuration {
            switch configuration.backend {
            case .inMemory: break
            default:
                guard checkpoints.isPersistent else {
                    throw GeniusLocusKitError.underlyingEstateFailure(reason: "fact extraction requires a durable queue for a persistent estate")
                }
            }
        }
        return checkpoints
    }
}
