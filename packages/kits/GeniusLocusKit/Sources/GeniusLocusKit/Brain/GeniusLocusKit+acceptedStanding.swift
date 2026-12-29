import Foundation
import LatticeLib
import LocusKit
import PersistenceKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// What a work key's acceptance pointer holds, for the scoring pass.
    internal enum AcceptedStanding: Equatable {
        /// No accepted result: the source is owed.
        case absent
        /// A result that settles the source.
        case readable
        /// An accepted result that can never be read (its id): owed, and replaced.
        case invalid(String)
    }

    /// Whether `work`'s accepted result settles its source. A complete result
    /// whose `prepare` with the score validator is `.invalid` never does: an
    /// `fdc-score.v1` artifact that fails validation, or a malformed one, can
    /// never be read. Its source is owed and scored again, and the new result
    /// replaces it (`DerivationStore.commitReplacingInvalid`; ruling Q1 A).
    /// Parts still arriving (`.waiting`) or a profile no longer qualified
    /// (`.refused`) is not invalid: that source stays settled. Each accepted
    /// source costs one `prepare` (part reads, digest, decode) per scan.
    internal static func acceptedStanding(work: WorkKey, source: Drawer, derivations: DerivationStore,
                                          catalog: LatticeLabelCatalog,
                                          policy: LatticeScorePolicy) async throws -> AcceptedStanding {
        guard let accepted = try await derivations.accepted(workKey: work) else { return .absent }
        guard accepted.outcome == .completeWithResults else { return .readable }
        let prepared = try await derivations.prepare(resultID: accepted.resultID,
            source: DerivationSourceSnapshot(revision: work.sourceRevision, text: source.content),
            policy: derivationPolicy(policy),
            validateArtifacts: { result, artifacts, current in
                validArtifact(result, artifacts: artifacts, source: current, catalog: catalog, policy: policy)
            })
        return prepared.disposition == .invalid ? .invalid(accepted.resultID) : .readable
    }
}
