import CryptoKit
import FactExtractionKit
import Foundation
import LocusKit
import SubstrateKernel

public extension GeniusLocusKit {
    /// Activate a source-exact classifier recipe. A nil language hint never
    /// authorizes filtering under a language-scoped policy. A close, or a
    /// close and reopen, during the extractor's re-activation throws
    /// `estateNotOpen` and restores nothing: the close dropped this open's
    /// qualifier, and a restore would hand it to the next open.
    func activateFactQualifier(_ qualifier: any FactQualifier, policy: FactQualificationPolicy,
                               languageHint: String? = nil, for handle: EstateHandle) async throws {
        _ = try estate(for: handle)
        let openGeneration = derivedRebuildGenerations[handle] // read before any await
        // The qualifier's package id is every qualification envelope's `packageId`.
        try GeniusLocusKitError.requireASCII(qualifier.packageID, setting: "packageId")
        // Its recipe id and the policy's profile id are the envelope's
        // `providerRecipeId` and `qualityProfileId`.
        try GeniusLocusKitError.requireASCII(qualifier.providerRecipeID, setting: "providerRecipeId")
        try GeniusLocusKitError.requireASCII(policy.profileID, setting: "profileId")
        let previous = (factQualifiers[handle], factQualificationPolicies[handle], factQualificationLanguages[handle])
        factQualifiers[handle] = qualifier
        factQualificationPolicies[handle] = policy
        factQualificationLanguages[handle] = languageHint
        do {
            if let extractor = factExtractors[handle], let recipe = factExtractorRecipeIDs[handle] {
                _ = try await activateFactExtractor(extractor, recipeID: recipe, for: handle)
            }
        } catch {
            guard isStillOpen(handle, since: openGeneration) else {
                throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
            }
            factQualifiers[handle] = previous.0; factQualificationPolicies[handle] = previous.1
            factQualificationLanguages[handle] = previous.2
            throw error
        }
    }
}
