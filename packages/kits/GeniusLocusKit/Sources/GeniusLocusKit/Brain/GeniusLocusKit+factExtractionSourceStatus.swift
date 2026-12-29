import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateTypes

extension GeniusLocusKit {
    /// `sourceID`'s fact-extraction state from the duty's checkpoint, or nil
    /// when the duty has not visited it (or the estate has no queue).
    public func factExtractionSourceStatus(_ handle: EstateHandle, sourceID: String) async throws -> FactExtractionSourceStatus? {
        _ = try estate(for: handle)
        guard let queue = dreamingQueues[handle] else { return nil }
        guard let payload = try await QueueCheckpointStore(queue: queue).read(id: Self.factWorkID(sourceID), stream: Self.factWorkStream)
        else { return nil }
        let state = try JSONDecoder().decode(FactExtractionProgress.self, from: payload)
        return FactExtractionSourceStatus(outcome: state.outcome, reason: state.reason, recipeID: state.recipeID)
    }
}
