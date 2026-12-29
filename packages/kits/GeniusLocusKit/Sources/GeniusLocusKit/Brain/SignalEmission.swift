import Foundation
import LocusKit

/// One unit of work a standing signal asks the substrate to do.
/// Architecture spec §11.1 enumerates exactly four classes; this
/// surface mirrors the contract.
///
/// `mutateCandidate` is routed through the `propose` verb per
/// §11.1 ("routed through `propose` for confirmation"); the scheduler
/// translates it into a `ProposalFrame` with `kind = "mutate_candidate"`
/// before dispatching, so callers do not need to perform that
/// rewrite themselves.
public enum SignalEmission: Sendable {
    case propose(ProposalFrame)
    case associate(AssociationFrame)
    case mutateCandidate(rowID: RowID, kind: MutationKind)
    case diagnostic(DiagnosticReport)

    /// Coarse identifier for the emission class. Used by the scheduler
    /// to wire each case to its routing arm and surfaced in
    /// diagnostics. The string values are stable.
    public var classTag: String {
        switch self {
        case .propose: return "propose"
        case .associate: return "associate"
        case .mutateCandidate: return "mutate_candidate"
        case .diagnostic: return "diagnostic"
        }
    }
}
