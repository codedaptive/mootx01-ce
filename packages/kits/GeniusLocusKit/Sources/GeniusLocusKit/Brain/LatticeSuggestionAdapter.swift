import Foundation
import LatticeLib
import LocusKit
import PersistenceKit

public enum LatticeSuggestionAdapter {
    public static let taskID = "lattice-score"
    public static let semanticRecipeID = "fdc-filing-review-v1"
    public static let shapeID = "fdc.filing"
    /// The artifact's id in a result's refs. An id, not the format version:
    /// it stays `fdc-score-v1` while the format moves (`artifactKind`).
    public static let artifactID = "fdc-score-v1"
    /// The score artifact's format: the `LatticeScoreResult` canonical bytes
    /// (`DerivationIdentity.canonicalData`, whose numbers are `JSONEncoder`'s;
    /// ruling Q2 B). A stored result of any other kind fails validation and
    /// its source is scored again.
    public static let artifactKind = "fdc-score.v2"

    public static func sourceRevision(estateID: String, source: Drawer) -> SourceRevision {
        SourceRevision(estateID: estateID, sourceID: source.id,
            contentDigest: DerivationIdentity.contentDigest(source.content),
            contextRevision: context(code: source.udcCode, parentID: source.parentNodeId,
                adjective: source.adjectiveBitmap, operational: source.operationalBitmap))
    }
    public static func context(code: String, parentID: String, adjective: Int64, operational: Int64) -> String {
        "fdc:\(code)|parent:\(parentID)|adjective:\(adjective)|operational:\(operational)"
    }
    public static func workKey(sourceRevision: SourceRevision, policy: LatticeScorePolicy) -> WorkKey {
        WorkKey(sourceRevision: sourceRevision, taskID: taskID, semanticRecipeID: semanticRecipeID,
            catalogID: policy.catalogID, targetPolicyRevision: policy.policyRevision)
    }
    public static func outcome(disposition: LatticeScoreDisposition, acceptedScore: Bool) -> DerivationOutcome {
        switch disposition {
        case .scored: acceptedScore ? .completeWithResults : .filteredNegative
        case .abstained: .filteredNegative
        case .partial: .partial
        case .unsupported: .unsupported
        }
    }
    public static func eligible(adjectiveBitmap: Int64, tombstoned: Bool) -> Bool {
        let state = adjectiveBitmap & 63
        let sensitivity = (adjectiveBitmap >> 6) & 63
        return !tombstoned && state <= 3 && (sensitivity == 0 || sensitivity == 16)
    }
    public static func sourceSnapshot(estateID: String, sourceID: String,
                                      row: StorageRow) -> DerivationSourceSnapshot? {
        guard case let .text(content)? = row["content"],
              case let .text(code)? = row["udcCode"],
              case let .text(parent)? = row["parent_node_id"],
              let adjective = integer(row["adjectiveBitmap"]),
              let operational = integer(row["operationalBitmap"]) else { return nil }
        let tombstoned: Bool
        if case .null? = row["tombstonedAt"] { tombstoned = false }
        else { tombstoned = row["tombstonedAt"] != nil }
        return DerivationSourceSnapshot(revision: SourceRevision(estateID: estateID,
            sourceID: sourceID, contentDigest: DerivationIdentity.contentDigest(content),
            contextRevision: context(code: code, parentID: parent,
                adjective: adjective, operational: operational)), text: content,
            eligible: eligible(adjectiveBitmap: adjective, tombstoned: tombstoned))
    }
    private static func integer(_ value: TypedValue?) -> Int64? {
        switch value { case let .int(number)?, let .bitmap(number)?: number; default: nil }
    }
}
