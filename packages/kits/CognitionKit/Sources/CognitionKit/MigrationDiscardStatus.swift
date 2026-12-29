import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import NeuronKit

/// The outcome for one branch id named in a discard, reported by
/// `confirmDiscard` and by the discard list of
/// `confirmPromotion(winnerBranchID:...)`. The raw values are the wire strings
/// the ARIA surface reports.
///
/// AriaMcpKit switches over this enum exhaustively. Adding a case breaks that
/// switch, so a new outcome needs a coordinated change there.
public enum MigrationDiscardStatus: String, Sendable, Equatable {
    /// The branch was disqualified and active, and this call discarded it.
    case discarded
    /// The branch was already discarded. A repeat discard is idempotent.
    case alreadyDiscarded = "already_discarded"
    /// The id is the promotion winner. The winner is never discarded here.
    /// Reported by `confirmPromotion(winnerBranchID:...)` only.
    case winnerSkipped = "winner_skipped"
    /// The id does not resolve to a branch the kit tracks. Reported by
    /// `confirmPromotion(winnerBranchID:...)` only. `confirmDiscard` refuses
    /// such an id instead.
    case unknown
    /// The branch was named, but its discard did not reach `discarded`.
    case failed
}
