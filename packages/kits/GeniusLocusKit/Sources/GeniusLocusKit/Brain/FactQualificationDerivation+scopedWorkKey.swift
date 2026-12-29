import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit
import SubstrateTypes

extension FactQualificationDerivation {
    /// The work key a chunk qualification for `shapes` over `scope` is filed
    /// under, derived from the whole-source key `base`. The positive route
    /// files one per chunk (`publishExclusions`), and the coverage and
    /// checkpoint checks derive it to decide whether a scoped exclusion clause
    /// is current.
    static func scopedWorkKey(_ base: WorkKey, shapes: [String], scope: SourceByteRange) -> WorkKey {
        let sorted = Array(Set(shapes)).sorted()
        return WorkKey(sourceRevision: base.sourceRevision, taskID: base.taskID,
            semanticRecipeID: base.semanticRecipeID, catalogID: base.catalogID,
            targetPolicyRevision: DerivationIdentity.contentDigest(base.targetPolicyRevision
                + "|qualification-scope-v1|\(scope.start):\(scope.end)|" + sorted.joined(separator: ",")))
    }
}
