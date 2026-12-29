import Foundation
import SubstrateTypes
import LocusKit

/// Slots for the `propose` verb.
///
/// `propose` creates a Proposal row with `state = pending` (cookbook
/// §10.7). Per AriaLexiconLib's flow taxonomy, `propose` is
/// substrate-driven — emitted by the Brain layer's standing signals,
/// not invoked synchronously by application callers. The GLK verb
/// surface defines the frame so the nine-verb shape is consistent.
public struct ProposeFrame: Sendable, Equatable {
    /// The row this proposal is about (the target). Carried as a
    /// `RowID` because the substrate's RowReference resolves through
    /// the proposal table at write time; that resolution is Brain-layer work.
    public let target: RowID
    /// Typed proposal taxonomy. See `ProposalKind` for the full
    /// vocabulary including production labels and test cases. The verb
    /// surface maps this GLK `ProposalKind` to a `LocusKit.ProposalKind`
    /// via `mapBrainKindToSubstrate`; the substrate-axis enum's rawValue
    /// is what is persisted.
    public let kind: ProposalKind
    /// Optional justification for the proposed change.
    public let justification: String?

    public init(target: RowID, kind: ProposalKind, justification: String? = nil) {
        self.target = target
        self.kind = kind
        self.justification = justification
    }
}
