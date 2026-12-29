import Foundation
import LocusKit

/// Brain-layer proposal frame for the `propose` verb.
/// `Verbs/ProposeFrame.swift` defines a separate `ProposeFrame` for the
/// substrate boundary; the Brain layer's emission carries the same
/// three fields and is converted to a `ProposeFrame` by the
/// scheduler before dispatch. Two types coexist because the Brain
/// layer's vocabulary is `ProposalFrame` (architecture spec §7.8.5
/// `SignalEmission`) and the substrate verb's vocabulary is
/// `ProposeFrame` (architecture spec §7.8.3 frames). Keeping the
/// names aligned to the spec avoids ambiguity for downstream agents.
public struct ProposalFrame: Sendable, Equatable, Codable {
    public let target: RowID
    /// Typed proposal taxonomy. See `ProposalKind` for the full
    /// vocabulary including production labels and test cases.
    public let kind: ProposalKind
    public let justification: String?

    public init(target: RowID, kind: ProposalKind, justification: String? = nil) {
        self.target = target
        self.kind = kind
        self.justification = justification
    }
}
