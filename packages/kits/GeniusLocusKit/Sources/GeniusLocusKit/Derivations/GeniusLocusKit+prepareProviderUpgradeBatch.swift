import Foundation
import FactExtractionKit
import LatticeLib
import QueueKit
import SubstrateTypes
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    /// A bounded duty entry: visits only explicitly selected immutable work revisions.
    /// It neither clears completion flags nor retires the accepted result.
    /// A stale handle (closed, never opened on this kit, or mid-close) throws
    /// `GeniusLocusKitError.estateNotOpen`. A close found at the check before
    /// a ticket is queued stops the batch: no later ticket is queued. A write
    /// already under way when the close starts may still land.
    func prepareProviderUpgradeBatch(_ handle: EstateHandle, taskID: String, limit: Int = 1,
                                     now: Int64) async throws -> [ProviderUpgradeTicket] {
        let storage = try openStorage(handle)
        let openGeneration = derivedRebuildGenerations[handle] // read before any await
        let feature = try await featurePreference(taskID: taskID, for: handle)
        try feature.upgradePolicy.validate(taskID: taskID, estateID: handle.estateUUID.uuidString.lowercased())
        guard feature.enabled, feature.upgradePolicy.mode == .selectedSources,
              let config = preferredWorkerConfigurations[handle] else { return [] }
        let queue = ProviderUpgradeStore(checkpoints: try await factCheckpoints(handle))
        let selected = try await queue.slice(policy: feature.upgradePolicy, taskID: taskID, limit: limit, now: now)
        let derivations = DerivationStore(storage: storage)
        var tickets: [ProviderUpgradeTicket] = []
        for work in selected {
            guard try await providerUpgradeSourceIsCurrent(work, for: handle),
                  let accepted = try await derivations.accepted(workKey: work),
                  let target = ProviderUpgradeSelection.target(accepted: accepted, configuration: config, feature: feature) else { continue }
            let desired = try ProviderUpgradeTicket(workKey: work, previousResultID: accepted.resultID,
                targetProfile: target, firstOwedAt: now)
            guard isStillOpen(handle, since: openGeneration) else {
                throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
            }
            let ticket = try await queue.enqueue(desired, now: now)
            if ticket.state == .pending { tickets.append(ticket) }
        }
        return tickets
    }
}
