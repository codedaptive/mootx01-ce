import Foundation
import FactExtractionKit
import LatticeLib
import QueueKit
import SubstrateTypes
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    func setLocalExecutionInputProvider(_ provider: LocalExecutionInputProvider?, for handle: EstateHandle) throws {
        _ = try estate(for: handle)
        localExecutionInputProviders[handle] = provider
    }

    func localExecutionEligibility(for handle: EstateHandle, taskID: String,
        request: LocalExecutionRequest = .backgroundBatch) async throws -> LocalExecutionReport {
        guard try await featureRuns(taskID: taskID, for: handle) else {
            return .init(eligibility: .disabled, reason: "featureDisabled", maximumSources: 0)
        }
        let context = try await preferredWorkerContext(for: handle, taskID: taskID)
        return LocalExecutionAdmission.evaluate(await localExecutionInputProviders[handle]?(),
            request: request, mode: context?.device.mode ?? .auto)
    }
}
