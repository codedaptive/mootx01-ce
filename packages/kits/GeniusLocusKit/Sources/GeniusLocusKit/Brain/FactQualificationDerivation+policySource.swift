import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit
import SubstrateTypes

extension FactQualificationDerivation {
    /// The qualification's identity inputs as one canonical JSON array, the
    /// twelve parts in this order: package id, provider recipe id, task recipe
    /// id, execution identity, shape catalog digest, profile id, mode,
    /// qualified-for-filtering (a JSON boolean), the languages (a JSON array
    /// sorted by UTF-8 bytes), language hint, and the positive and negative
    /// thresholds' IEEE-754 bit patterns in lowercase hex.
    ///
    /// Why an array and not a separator join: the ids, the languages and the
    /// hint are free text (ASCII is the only rule on three of them), so any
    /// separator can occur inside a part. JSON string escaping makes the
    /// encoding injective: two different inputs never give the same bytes. A
    /// missing execution identity or hint is `null`, never `""`, so absent
    /// and empty stay distinct. The languages are sorted by bytes, not by
    /// `String` comparison, which treats canonically equivalent spellings as
    /// equal and would leave their order to the input. The bytes are
    /// `DerivationIdentity.canonicalData` (no slash escaping); the shared
    /// fixture `P14-qualification-work-key.json` pins them.
    static func policySource(qualifier: any FactQualifier, policy: FactQualificationPolicy,
                             languageHint: String?) -> Data {
        let parts = PolicySource(packageID: qualifier.packageID, providerRecipeID: qualifier.providerRecipeID,
            taskRecipeID: qualifier.taskRecipeID, executionIdentity: qualifier.executionIdentity,
            profileID: policy.profileID, mode: policy.mode.rawValue, qualifiedForFiltering: policy.qualifiedForFiltering,
            languages: policy.languages.sorted { $0.utf8.lexicographicallyPrecedes($1.utf8) },
            languageHint: languageHint,
            positive: String(policy.positiveThreshold.bitPattern, radix: 16),
            negative: String(policy.negativeThreshold.bitPattern, radix: 16))
        // Encoding an array of strings, nulls, a boolean and a string array
        // cannot fail; a failure would be a Foundation defect, not an input.
        guard let data = try? DerivationIdentity.canonicalData(parts) else {
            preconditionFailure("qualification policy source is not encodable")
        }
        return data
    }

    /// The twelve parts, encoded positionally (`policySource`).
    private struct PolicySource: Encodable {
        let packageID, providerRecipeID, taskRecipeID: String
        let executionIdentity: String?
        let profileID, mode: String
        let qualifiedForFiltering: Bool
        let languages: [String]
        let languageHint: String?
        let positive, negative: String
        func encode(to encoder: any Encoder) throws {
            var array = encoder.unkeyedContainer()
            try array.encode(packageID); try array.encode(providerRecipeID); try array.encode(taskRecipeID)
            if let executionIdentity { try array.encode(executionIdentity) } else { try array.encodeNil() }
            try array.encode(FactShapeCatalog.digest); try array.encode(profileID); try array.encode(mode)
            try array.encode(qualifiedForFiltering); try array.encode(languages)
            if let languageHint { try array.encode(languageHint) } else { try array.encodeNil() }
            try array.encode(positive); try array.encode(negative)
        }
    }
}
