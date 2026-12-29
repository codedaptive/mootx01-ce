import LocusKit

/// The result of filing a batch of selected contradiction proposals in one
/// serializable LocusKit transaction.
public enum ConflictProposalBatchOutcome: Sendable, Equatable {
    /// One LocusKit result per selection, in input order.
    case filed([FiledConflictProposalOutcome])
    /// The first stale selection's zero-based index and its drawers. The whole
    /// batch rolled back: nothing was filed.
    case stale(index: Int, sourceDrawerID: String, targetDrawerID: String)
}
