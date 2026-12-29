import CryptoKit
import FactExtractionKit
import Foundation
import LocusKit
import SubstrateKernel

public extension GeniusLocusKit {
    /// Detach the runtime without changing the registry or its debt bits.
    func unregisterFactExtractor(for handle: EstateHandle) {
        factExtractors[handle] = nil
        factExtractorRecipeIDs[handle] = nil
        factQualifiers[handle] = nil
        factQualificationPolicies[handle] = nil
        factQualificationLanguages[handle] = nil
    }

    func registeredFactExtractor(for handle: EstateHandle) -> (any FactExtractor)? {
        factExtractors[handle]
    }
}
