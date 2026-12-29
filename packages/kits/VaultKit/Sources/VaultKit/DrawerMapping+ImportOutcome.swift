import Foundation
import GeniusLocusKit
import LocusKit

// DrawerMapping.ImportOutcome, the outcome of importing a single note.
extension DrawerMapping {

    // MARK: - Import: IR → estate via the capture seam

    /// Outcome of importing a single note.
    public enum ImportOutcome: Sendable, Equatable {
        /// A drawer was captured for a new lineage.
        case written(tunnelsCreated: Int, fdcClassified: Bool)
        /// A re-import superseded the existing drawer for this lineage.
        case updated(tunnelsCreated: Int, fdcClassified: Bool)
        /// The note could not be imported (e.g. empty content would
        /// violate I-5); nothing was written.
        case skipped(reason: String)
        /// Re-import of a note whose lineage exists and content is
        /// byte-identical to the active drawer. No supersession, no
        /// UUID rotation — idempotent no-op.
        case skippedUnchanged
        /// Re-import of a note whose lineage was previously erased
        /// (withdrawn) in the estate. The tombstone is respected;
        /// the note is NOT resurrected.
        case skippedTombstoned
        /// The typed `VerbError.disciplineViolation` refused an update: the
        /// predecessor's belief state did not admit the supersede transition.
        /// Contested→Superseded is admitted, so a Contested predecessor does not
        /// cause this refusal. The cascade is all-or-nothing (LocusKit 3.92.0):
        /// the successor row, its tunnel and its audit roll back, leaving the
        /// predecessor unchanged. The case keeps its name; its count is surfaced
        /// in `ImportReport.drawersSkippedPartialWrite`, apart from plain skips
        /// on new lineages. A refused bulk batch is re-run per item through this
        /// same classification, by the vault and MemPalace-through-NoteIR imports
        /// (VaultBridge) and by the direct palace import (PalaceBridge), before
        /// the import writes its receipt.
        case skippedWithPartialWrite(reason: String)
    }
}
