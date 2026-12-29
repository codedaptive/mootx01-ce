// AriaV2GeniusLocusOrchestrationProvider.swift —AriaV2GeniusLocusOrchestrationProvider: stored properties, inits and cue grounding.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// Typed production adapter for the selected v2 orchestration operations.
///
/// It binds the v2 protocol directly to the lower recipe and federation
/// surfaces.  In particular, it never calls `ToolDispatcher`, and it never
/// projects a legacy `ToolResult` back into typed data.
///
/// `AriaV2FederatedSearchData` represents one grant-authorized source
/// contribution. The v2 operation has no aggregate contribution shape, so a
/// fan-out that authorizes zero or more than one source is refused explicitly
/// rather than returning an incomplete contribution set.
public struct AriaV2GeniusLocusOrchestrationProvider: AriaV2OrchestrationProvider, Sendable {
    public let kit: GeniusLocusKit
    public let handle: EstateHandle
    public let federationSources: [EstateHandle]

    public init(kit: GeniusLocusKit, handle: EstateHandle, federationSources: [EstateHandle]) {
        self.kit = kit
        self.handle = handle
        self.federationSources = federationSources
    }

    /// Construction for a host with exactly one candidate peer. The runtime
    /// gate still refuses when that peer is not authorized.
    public init(kit: GeniusLocusKit, handle: EstateHandle, federationSource: EstateHandle) {
        self.init(kit: kit, handle: handle, federationSources: [federationSource])
    }

    /// A caller who SENT a cue must never receive an unscoped estate digest.
    /// A query of nothing but stopwords and fragments grounds on nothing, and
    /// answering it from the whole estate returns something that reads like an
    /// answer to the question asked. That is worse than a refusal, so it is
    /// one. An ABSENT query is a different thing and stays allowed: synthesis
    /// without a cue is a supported shape.
    static func groundedCueTerms(_ query: String?) throws -> [String] {
        guard let query else { return [] }
        let terms = cueTerms(query)
        guard !terms.isEmpty else {
            throw AriaV2InvalidArgument(
                path: "query",
                message: "query contains no usable terms (all tokens are stopwords or too "
                    + "short); provide distinctive words to ground on").jsonRPCError
        }
        return terms
    }

    /// Stopwords dropped from a cue before grounding.
    private static let cueStopwords: Set<String> = [
        "the", "and", "for", "are", "was", "were", "has", "have", "had", "did", "does", "not",
        "with", "that", "this", "from", "they", "their", "them", "then", "than", "there", "these",
        "those", "you", "your", "what", "when", "where", "which", "who", "whom", "why", "how",
        "will", "would", "could", "should", "about", "been", "being", "into", "over", "under", "after",
        "before", "between", "during", "any", "all", "each", "most", "some", "such", "can", "may",
        "might", "must", "shall", "its", "his", "her", "him", "she", "our", "out", "but", "per",
        "via", "also", "just", "only", "very", "much", "more",
    ]

    /// Cap on cue terms.
    private static let cueTermLimit = 12

    /// Lowercase, drop stopwords and fragments shorter than three characters
    /// unless they carry a digit, de-duplicate, and cap.
    private static func cueTerms(_ query: String) -> [String] {
        var terms: [String] = []
        for raw in query.split(whereSeparator: { !$0.isLetter && !$0.isNumber }) {
            let term = raw.lowercased()
            if term.isEmpty
                || (term.count < 3 && !term.contains(where: \.isNumber))
                || cueStopwords.contains(term)
                || terms.contains(term) {
                continue
            }
            terms.append(term)
            if terms.count == cueTermLimit { break }
        }
        return terms
    }
}
