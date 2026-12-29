import Foundation
import FactExtractionKit
import LatticeLib
import QueueKit
import SubstrateTypes
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    /// Recheck consent/source/profile before a queued ticket enters the provider path.
    /// The returned context admits only this target; ordinary policy/claims/resources still apply.
    func providerUpgradeContext(_ ticket: ProviderUpgradeTicket, for handle: EstateHandle) async throws -> PreferredWorkerContext? {
        let feature = try await featurePreference(taskID: ticket.workKey.taskID, for: handle)
        guard feature.enabled, feature.upgradePolicy.mode == .selectedSources,
              feature.upgradePolicy.workKeys.contains(ticket.workKey),
              try await providerUpgradeSourceIsCurrent(ticket.workKey, for: handle),
              let context = try await preferredWorkerContext(for: handle, taskID: ticket.workKey.taskID),
              registry[handle] != nil, let storage = storages[handle], let accepted = try await DerivationStore(storage: storage).accepted(workKey: ticket.workKey),
              let target = ProviderUpgradeSelection.target(accepted: accepted, configuration: context.configuration, feature: feature),
              target == ticket.targetProfile else { return nil }
        let checkpoints = try await factCheckpoints(handle)
        let current = try await ProviderUpgradeStore(checkpoints: checkpoints).ticket(id: ticket.id)
        guard current?.state == .pending else { return nil }
        let config = context.configuration
        return PreferredWorkerContext(configuration: .init(localDeviceID: config.localDeviceID, language: config.language,
            authorizedScopeRef: config.authorizedScopeRef, catalog: [target], resourceClass: config.resourceClass, policy: config.policy),
            store: context.store, feature: .init(taskID: feature.taskID, enabled: feature.enabled,
                desiredQualityProfile: target.qualityProfileID, upgradePolicy: feature.upgradePolicy),
            device: context.device, localExecutionInput: context.localExecutionInput)
    }
}
