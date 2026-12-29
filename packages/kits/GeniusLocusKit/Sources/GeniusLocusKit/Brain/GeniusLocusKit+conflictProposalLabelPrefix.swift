import Foundation
import LocusKit
import SubstrateML

public extension GeniusLocusKit {

    /// Label prefix for typed-lane proposals; the rule@version after it
    /// is the F15 renewal key.
    static let conflictProposalLabelPrefix = "dcp: "

    /// Label prefixes for the lexical-tier proposals; the
    /// cueKind@cueVersion after each is the renewal key (F15 mirror).
    static let tier2ProposalLabelPrefix = "tier2:"
    static let tier3ProposalLabelPrefix = "tier3:"

    /// Version of the lexical cue engine as a REJECTION-RENEWAL key
    /// (mirror of F15's rule version). Bump when `ConflictCue`'s
    /// classification meaningfully evolves: a pair rejected under
    /// cueKind@1 files a NEW instance under cueKind@2 — the new engine is new evidence.
    static let conflictCueVersion = 1
}
