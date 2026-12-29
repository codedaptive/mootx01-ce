import CryptoKit
import FactExtractionKit
import Foundation
import LocusKit
import SubstrateKernel

public extension GeniusLocusKit {
    /// Each invocation pays at most one source-exact chunk per selected memory.
    /// Queue checkpoints make both this compatibility entry and the duty resumable.
    /// A close, or a close and reopen, during the batch throws `estateNotOpen`
    /// and marks no census.
    func runFactExtractionBatch(
        _ handle: EstateHandle, limit: Int = 16, now: Date, executionRequest: LocalExecutionRequest = .backgroundBatch
    ) async throws -> FactExtractionBatchResult {
        let openGeneration = derivedRebuildGenerations[handle] // read before any await
        guard let work = try await prepareFactExtractionBatch(handle, limit: limit, now: now, executionRequest: executionRequest) else {
            return FactExtractionBatchResult(completedSources: 0, factsFiled: 0,
                candidatesRejected: 0, skippedSources: 0, failedSources: 0)
        }
        let result = try await work.run()
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        if result.factsFiled > 0 {
            dutyBatchRan(.spanEncode, in: handle)
            try await noteFactsPublished(in: handle)
        }
        return result
    }
}
