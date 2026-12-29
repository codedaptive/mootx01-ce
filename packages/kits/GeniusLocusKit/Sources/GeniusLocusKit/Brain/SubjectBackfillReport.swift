
import Foundation
import LocusKit

/// One sweep's outcome. All counts are per-call (bounded by the batch
/// limit), except `remainingDebt` which is the estate-wide presence
/// debt AFTER the sweep — the drain lane's `pending`.
public struct SubjectBackfillReport: Sendable, Equatable {
    /// Subjects written this sweep.
    public let written: Int
    /// Drawers refused this sweep, by the producer or by the register
    /// contract rejecting its answer; each carries the producer's refusal
    /// marker and has left its lane.
    public let refused: Int
    /// Producer outputs skipped without a mark. The sweep settles every
    /// register-rejected answer as a refusal, so this reads 0; it stays in
    /// the report so a regression to skipping shows.
    public let skippedInadmissible: Int
    /// Estate-wide subject debt after the sweep.
    public let remainingDebt: Int
}
