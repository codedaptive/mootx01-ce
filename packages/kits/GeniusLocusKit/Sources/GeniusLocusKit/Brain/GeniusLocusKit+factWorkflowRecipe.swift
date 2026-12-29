import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateTypes

extension GeniusLocusKit {
    /// The host recipe id for `base`: the root (`base` up to any
    /// `|fact-workflow-v2|` marker, so re-wrapping an id is a no-op), the
    /// marker, and the SHA-256 (lowercase hex) of `factWorkflowRecipeSource`.
    static func factWorkflowRecipe(_ base: String, spec: FactExtractorModelSpec,
                                   executionIdentity: String? = nil, capabilities: [FactShapeCapability]? = nil,
                                   qualifier: (any FactQualifier)? = nil, policy: FactQualificationPolicy? = nil,
                                   languageHint: String? = nil) -> String {
        let marker = "|fact-workflow-v2|"
        let root = base.components(separatedBy: marker)[0]
        return root + marker + DerivationIdentity.rawDigest(factWorkflowRecipeSource(spec: spec,
            executionIdentity: executionIdentity, capabilities: capabilities, qualifier: qualifier,
            policy: policy, languageHint: languageHint))
    }

    /// The recipe's identity inputs as one canonical JSON array, in this order: provider id, model id,
    /// model version, schema version, maximum input characters and maximum
    /// facts per source (JSON integers), the extractor's execution identity,
    /// its shape capabilities (an array; null when the extractor is not
    /// shaped), the qualifier as [package id, provider recipe id, task recipe
    /// id, execution identity], the qualification policy as [mode, profile
    /// id, qualified-for-filtering (a JSON boolean), languages (sorted by
    /// UTF-8 bytes), positive and negative thresholds' IEEE-754 bit patterns
    /// in lowercase hex], the qualification language hint, and this port's
    /// behaviour tokens. Every missing value is `null`.
    ///
    /// Why an array and not a separator join: the spec fields, the
    /// qualifier ids and the languages are free text (ASCII is the only rule
    /// on three of them), so any separator can occur inside a part, and a
    /// missing execution identity written as "" equals an empty one. JSON
    /// string escaping makes the encoding injective. The bytes are
    /// `DerivationIdentity.canonicalData` (sorted keys inside a capability,
    /// no slash escaping); the shared fixture `P14-fact-workflow-recipe.json`
    /// pins them.
    static func factWorkflowRecipeSource(spec: FactExtractorModelSpec, executionIdentity: String?,
                                         capabilities: [FactShapeCapability]?, qualifier: (any FactQualifier)?,
                                         policy: FactQualificationPolicy?, languageHint: String?) -> Data {
        let source = FactWorkflowRecipeSource(spec: spec, executionIdentity: executionIdentity,
            capabilities: capabilities,
            qualifier: qualifier.map { [$0.packageID, $0.providerRecipeID, $0.taskRecipeID, $0.executionIdentity] },
            policy: policy.map { FactWorkflowRecipeSource.Policy(mode: $0.mode.rawValue, profileID: $0.profileID,
                qualifiedForFiltering: $0.qualifiedForFiltering,
                languages: $0.languages.sorted { $0.utf8.lexicographicallyPrecedes($1.utf8) },
                positive: String($0.positiveThreshold.bitPattern, radix: 16),
                negative: String($0.negativeThreshold.bitPattern, radix: 16)) },
            languageHint: languageHint)
        // Strings, integers, nulls, a boolean and arrays of them always
        // encode; a failure would be a Foundation defect, not an input.
        guard let data = try? DerivationIdentity.canonicalData(source) else {
            preconditionFailure("fact workflow recipe source is not encodable")
        }
        return data
    }

    /// The behaviours this port's formula carries, in a fixed order. A new
    /// behaviour appends a token, which changes every recipe id.
    static let factWorkflowBehaviours = [
        "original-overlap-v2", "array-prompt-v2", "partial-facts-v1", "source-word-boundary-v1",
        "source-attribution-v2", "canonical-association-v2", "source-value-recovery-v1", "grounding-v1",
        "eligibility-v1",
    ]
}

/// The recipe source's parts, encoded positionally
/// (`GeniusLocusKit.factWorkflowRecipeSource`).
private struct FactWorkflowRecipeSource: Encodable {
    struct Policy: Encodable {
        let mode, profileID: String
        let qualifiedForFiltering: Bool
        let languages: [String]
        let positive, negative: String
        func encode(to encoder: any Encoder) throws {
            var array = encoder.unkeyedContainer()
            try array.encode(mode); try array.encode(profileID); try array.encode(qualifiedForFiltering)
            try array.encode(languages); try array.encode(positive); try array.encode(negative)
        }
    }
    let spec: FactExtractorModelSpec
    let executionIdentity: String?
    let capabilities: [FactShapeCapability]?
    /// [package id, provider recipe id, task recipe id, execution identity].
    let qualifier: [String?]?
    let policy: Policy?
    let languageHint: String?
    func encode(to encoder: any Encoder) throws {
        var array = encoder.unkeyedContainer()
        try array.encode(spec.providerID); try array.encode(spec.modelID)
        try array.encode(spec.modelVersion); try array.encode(spec.schemaVersion)
        try array.encode(spec.maximumInputCharacters); try array.encode(spec.maximumFactsPerSource)
        // `encode(_: Optional)` would write the wrapped value, so a missing
        // value is written as an explicit null.
        if let executionIdentity { try array.encode(executionIdentity) } else { try array.encodeNil() }
        if let capabilities { try array.encode(capabilities) } else { try array.encodeNil() }
        if let qualifier {
            var parts = array.nestedUnkeyedContainer()
            for part in qualifier { if let part { try parts.encode(part) } else { try parts.encodeNil() } }
        } else { try array.encodeNil() }
        if let policy { try array.encode(policy) } else { try array.encodeNil() }
        if let languageHint { try array.encode(languageHint) } else { try array.encodeNil() }
        try array.encode(GeniusLocusKit.factWorkflowBehaviours)
    }
}
