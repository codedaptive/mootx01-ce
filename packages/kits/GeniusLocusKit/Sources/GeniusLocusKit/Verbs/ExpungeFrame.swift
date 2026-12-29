import Foundation
import SubstrateTypes
import LocusKit

/// Slots for the `expunge` verb.
///
/// `expunge` tombstones a row and zeroizes its content blob
/// (cookbook §10.5). Destructive: requires explicit `confirmation`
/// at the GLK boundary so a wrong-button press cannot tombstone.
public struct ExpungeFrame: Sendable, Equatable {
    /// The drawer to expunge.
    public let rowID: RowID
    /// Required free-text justification. Written into the audit row
    /// before content is zeroized so the fact-of-expunge survives.
    public let reason: String
    /// Must be `true` for the verb to proceed. False signals "asked
    /// but did not confirm" and the verb raises
    /// `VerbError.expungeNotConfirmed`.
    public let confirmation: Bool
    /// The caller's unlock (LOCUSKIT_SPEC § B-8c). The
    /// storage tombstone reads each record's tier, read up, inside its own
    /// transaction; a record above this unlock (the target or a lineage
    /// sibling) is skipped and counted in
    /// `ExpungeVerbOutcome.skippedAboveUnlock`, never an error. The default
    /// `.elevated` is the posture of a caller with no explicit unlock (the
    /// consolidation daemon's defrag); the ARIA door and the community review
    /// pass the caller's own maximum sensitivity.
    public let sensitivityCeiling: AdjectiveSensitivity
    /// The caller's exportable-only posture, the other half of its unlock
    /// (LOCUSKIT_SPEC § B-8c). When true, a record whose exportability is
    /// not public (the target or a lineage sibling) is skipped and counted
    /// in `ExpungeVerbOutcome.skippedNotExportable`, never named. The ARIA
    /// door passes its context's `exportableOnly`; every other caller keeps
    /// the default `false`.
    public let exportableOnly: Bool

    public init(rowID: RowID, reason: String, confirmation: Bool,
                sensitivityCeiling: AdjectiveSensitivity = .elevated,
                exportableOnly: Bool = false) {
        self.rowID = rowID
        self.reason = reason
        self.confirmation = confirmation
        self.sensitivityCeiling = sensitivityCeiling
        self.exportableOnly = exportableOnly
    }
}
