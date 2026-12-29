import ConvergenceKit
import FactExtractionKit
import Foundation
import LatticeLib
import LocusKit
import os
import PersistenceKit
import QueueKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// Preserves the lattice adapter's snapshot, whose authorization is independent of eligibility.
    /// Fact-extraction authorization follows its source eligibility.
    internal nonisolated static func receiverSnapshot(result: DerivationResult, sourceID: String,
                                                      row: StorageRow) -> DerivationSourceSnapshot? {
        guard case let .text(content)? = row["content"] else { return nil }
        let state: Int64
        switch row["adjectiveBitmap"] {
        case .bitmap(let value)?, .int(let value)?: state = value
        default: return nil
        }
        let raw = state & 63, tier = (state >> 6) & 63
        let tombstoned: Bool = {
            if case .null? = row["tombstonedAt"] { return false }
            return row["tombstonedAt"] != nil
        }()
        // Eligibility is the task's own rule. The lattice task keeps its adapter's
        // Cluster-A rule; every other task (fact extraction) takes a fact-extraction
        // source: Cluster A plus superseded, read through LocusKit's public typed
        // `State` decode so an undeclared raw (decoded as rejected) is ineligible,
        // not read as live. Tier 0 or 16 and the tombstone rule apply to both.
        let revision: SourceRevision
        let eligible: Bool
        if result.workKey.taskID == LatticeSuggestionAdapter.taskID {
            return LatticeSuggestionAdapter.sourceSnapshot(estateID: result.workKey.sourceRevision.estateID,
                sourceID: sourceID, row: row)
        } else {
            let extractable = State(rawValue: Int(raw)).map { $0.isClusterA || $0 == .superseded } ?? false
            eligible = !tombstoned && extractable && (tier == 0 || tier == 16)
            let operational: Int64
            switch row["operationalBitmap"] {
            case .bitmap(let value)?, .int(let value)?: operational = value
            default: return nil
            }
            revision = .init(estateID: result.workKey.sourceRevision.estateID, sourceID: sourceID,
                contentDigest: DerivationIdentity.contentDigest(content),
                contextRevision: "content-kind:\((operational >> 6) & 63)")
        }
        return .init(revision: revision, text: content, eligible: eligible, authorized: eligible)
    }
}
