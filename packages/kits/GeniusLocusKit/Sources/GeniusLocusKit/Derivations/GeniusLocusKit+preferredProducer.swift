import Foundation
import FactExtractionKit
import LatticeLib
import QueueKit
import SubstrateTypes
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    /// Source-level public disposition remains available before a local runtime
    /// registers. Owed source bits are not cleared by deferral or unavailability.
    func preferredProducer(work: WorkKey, shapeIDs: Set<String>, firstOwedAt: Int64,
                           for handle: EstateHandle, now: Int64, executionRequest: LocalExecutionRequest = .backgroundBatch) async throws -> PreferredWorkerDecision? {
        guard try await featureRuns(taskID: work.taskID, for: handle) else {
            return PreferredWorkerDecision(execution: .disabled, selectedDeviceID: nil, registrationID: nil,
                reason: "featureDisabled", reconsiderAt: nil)
        }
        guard let context = try await preferredWorkerContext(for: handle, taskID: work.taskID) else { return nil }
        return try await context.status(work: work, shapeIDs: shapeIDs, firstOwedAt: firstOwedAt, now: now, executionRequest: executionRequest)
    }
}
