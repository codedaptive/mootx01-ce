import CryptoKit
import FactExtractionKit
import Foundation
import LocusKit
import SubstrateKernel

public extension GeniusLocusKit {
    static func factSemanticKey(
        _ candidate: GroundedFactCandidate,
        digest: String,
        spec: FactExtractorModelSpec
    ) -> String {
        [
            digest, spec.providerID, spec.modelID, spec.modelVersion,
            spec.schemaVersion, candidate.subject, candidate.predicate,
            candidate.object, candidate.evidenceQuote,
            String(candidate.evidenceSpan.start), String(candidate.evidenceSpan.end),
        ].joined(separator: "\u{0}")
    }
}
