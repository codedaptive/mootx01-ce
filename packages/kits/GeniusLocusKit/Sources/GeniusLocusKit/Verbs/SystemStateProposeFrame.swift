import Foundation

/// The input to `GeniusLocusKit.proposeSystemState(_:_:now:)`: a proposal
/// about the estate's own state rather than about a drawer.
///
/// `target` is a system-state key (an audit-integrity key such as
/// `audit-break-<tag>`, or a by-reference drift key); it names no drawer, and
/// none is looked up. The caller supplies `id`, so the same inputs file the
/// same row.
public struct SystemStateProposeFrame: Sendable, Equatable {
    /// The proposal id. GLK mints none.
    public let id: String
    /// The system-state key the proposal targets. Not a drawer id.
    public let target: String
    /// The Brain-layer kind, mapped to the substrate kind by
    /// `GeniusLocusKit.mapBrainKindToSubstrate`.
    public let kind: ProposalKind
    /// Why the proposal was filed, if the caller says.
    public let justification: String?

    public init(id: String, target: String, kind: ProposalKind, justification: String? = nil) {
        self.id = id
        self.target = target
        self.kind = kind
        self.justification = justification
    }
}
