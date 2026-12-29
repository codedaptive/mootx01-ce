import Foundation
import FactExtractionKit
import LatticeLib
import QueueKit
import SubstrateTypes
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    /// A heartbeat advertises only the locally installed active recipe that the
    /// accepted catalog approves. It never makes an absent package eligible.
    func refreshFactProviderRegistration(for handle: EstateHandle, now: Int64) async throws {
        guard let config = preferredWorkerConfigurations[handle], let extractor = factExtractors[handle],
              let recipe = factExtractorRecipeIDs[handle] else { return }
        let package = "\(extractor.spec.modelID)@\(extractor.spec.modelVersion)"
        for profile in config.catalog where profile.taskID == FactDerivationAdapter.taskID
            && profile.packageID == package && profile.providerRecipeID == recipe && profile.language == config.language {
            let digest = DerivationIdentity.digest(namespace: "moot.provider-registration.v1",
                canonicalData: Data("\(config.localDeviceID)|\(profile.taskID)|\(package)|\(recipe)".utf8))
            let registration = ProviderRegistration(id: try DerivationIdentity.resultID(digest: digest),
                deviceID: config.localDeviceID, taskID: profile.taskID, packageID: package,
                providerRecipeID: recipe, contractVersion: profile.contractVersion, qualityProfileID: profile.qualityProfileID,
                languageSet: [config.language], shapeIDs: profile.shapeIDs.sorted(), authorizedScopeRef: config.authorizedScopeRef,
                resourceClass: config.resourceClass, readiness: .lazyReady, issuedAt: now,
                expiresAt: now + config.policy.registrationMaxAgeMillis,
                recordRevision: HLC(physicalTime: now, logicalCount: 0, nodeID: 0))
            try await registerProvider(registration, for: handle, now: now)
        }
    }
}
