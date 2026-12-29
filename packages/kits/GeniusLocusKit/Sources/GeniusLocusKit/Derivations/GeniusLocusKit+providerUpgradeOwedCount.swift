import Foundation
import FactExtractionKit
import LatticeLib
import QueueKit
import SubstrateTypes
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    /// Scheduler debt probe, bounded by the explicit policy (maximum 128 work keys).
    /// A stale handle (closed, never opened on this kit, or mid-close) throws
    /// `GeniusLocusKitError.estateNotOpen`.
    func providerUpgradeOwedCount(_ handle: EstateHandle, taskID: String) async throws -> Int {
        let storage = try openStorage(handle)
        let feature = try await featurePreference(taskID: taskID, for: handle)
        try feature.upgradePolicy.validate(taskID: taskID, estateID: handle.estateUUID.uuidString.lowercased())
        guard feature.enabled, feature.upgradePolicy.mode == .selectedSources,
              let config = preferredWorkerConfigurations[handle] else { return 0 }
        let queue = ProviderUpgradeStore(checkpoints: try await factCheckpoints(handle))
        let derivations = DerivationStore(storage: storage)
        var count = 0
        for work in feature.upgradePolicy.workKeys {
            guard try await providerUpgradeSourceIsCurrent(work, for: handle),
                  let accepted = try await derivations.accepted(workKey: work),
                  let target = ProviderUpgradeSelection.target(accepted: accepted, configuration: config, feature: feature) else { continue }
            let desired = try ProviderUpgradeTicket(workKey: work, previousResultID: accepted.resultID, targetProfile: target, firstOwedAt: 0)
            let existing = try await queue.ticket(id: desired.id)
            if (existing?.state ?? .pending) == .pending { count += 1 }
        }
        return count
    }
}
