import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit
import SubstrateTypes

/// A negative classification is its own accepted derivation. It never writes
/// facts or marks the source as extracted, empty, or rejected.
enum FactQualificationDerivation {
    static let taskID = "fact-qualification"
    static let semanticRecipeID = "shape-classifier-v1"

    /// The whole-source qualification work key for `source` under `qualifier`
    /// and `policy`.
    static func workKey(estateID: String, source: Drawer, qualifier: any FactQualifier,
                        policy: FactQualificationPolicy, languageHint: String?) -> WorkKey {
        workKey(revision: FactDerivationAdapter.sourceRevision(estateID: estateID, source: source),
                qualifier: qualifier, policy: policy, languageHint: languageHint)
    }

    /// The whole-source qualification work key for a source revision. Its
    /// target policy revision is the SHA-256 (lowercase hex) of the exact
    /// `policySource` bytes.
    static func workKey(revision: SourceRevision, qualifier: any FactQualifier,
                        policy: FactQualificationPolicy, languageHint: String?) -> WorkKey {
        WorkKey(sourceRevision: revision, taskID: taskID,
            semanticRecipeID: semanticRecipeID, catalogID: FactShapeCatalog.catalogID,
            targetPolicyRevision: DerivationIdentity.rawDigest(policySource(qualifier: qualifier, policy: policy,
                                                                            languageHint: languageHint)))
    }
}
