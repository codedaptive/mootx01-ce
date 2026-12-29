import Foundation
import FactExtractionKit
import LatticeLib
import QueueKit
import SubstrateTypes
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    func refreshLatticeProviderRegistration(for handle: EstateHandle, scorer: any LatticeScorer, now: Int64) async throws {
        guard let config = preferredWorkerConfigurations[handle] else { return }
        for profile in config.catalog where profile.taskID == LatticeSuggestionAdapter.taskID
            && profile.packageID == scorer.packageID && profile.providerRecipeID == scorer.providerRecipeID
            && profile.qualityProfileID == scorer.policyProfileID && profile.language == config.language
            && scorer.supportedLanguages.contains(config.language) {
            let digest = DerivationIdentity.digest(namespace: "moot.provider-registration.v1",
                canonicalData: Data("\(config.localDeviceID)|\(profile.taskID)|\(scorer.packageID)|\(scorer.providerRecipeID)".utf8))
            try await registerProvider(ProviderRegistration(id: try DerivationIdentity.resultID(digest: digest),
                deviceID: config.localDeviceID, taskID: profile.taskID, packageID: scorer.packageID,
                providerRecipeID: scorer.providerRecipeID, contractVersion: profile.contractVersion,
                qualityProfileID: profile.qualityProfileID, languageSet: [config.language],
                shapeIDs: profile.shapeIDs.sorted(), authorizedScopeRef: config.authorizedScopeRef,
                resourceClass: config.resourceClass, readiness: .lazyReady, issuedAt: now,
                expiresAt: now + config.policy.registrationMaxAgeMillis,
                recordRevision: HLC(physicalTime: now, logicalCount: 0, nodeID: 0)), for: handle, now: now)
        }
    }
}
