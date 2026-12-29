import Foundation

// ImportReport, the counts an import run returns.
/// Counts returned by an import run.
public struct ImportReport: Sendable, Equatable {

    /// Drawers captured for a lineage not previously present.
    public var drawersWritten: Int

    /// Re-imports that superseded an existing drawer (idempotent update).
    public var drawersUpdated: Int

    /// `.references` tunnels created across all notes (post-dedup).
    public var tunnelsCreated: Int

    /// Notes that could not be imported (e.g. empty content under I-5).
    public var itemsSkipped: Int

    /// Drawers VaultKit counted as classified from an explicit frontmatter
    /// `udc`. Reflects VaultKit's mapping, not capture-seam classification.
    public var fdcClassified: Int

    /// Drawers VaultKit counted as unclassified with the `"000"` sentinel.
    /// GeniusLocusKit's capture seam may store a real UDC; this counter
    /// reflects VaultKit's mapping, not the stored drawer's classification.
    public var fdcUnclassified: Int

    /// Per-field count of imported notes whose value for that `NoteIR`
    /// field did not ride into the substrate (zero-loss invariant C-13:
    /// any dropped field is recorded, never silent). Keys are `NoteIR`
    /// field names. All structured fields land: facts and scope as KG facts,
    /// hierarchy as the full room path, tags as KG facts (subject "tag:<t>",
    /// predicate "tagged"), and kind != "note" as a KG fact (subject
    /// "record:kind", predicate "is"). The dictionary is empty for the current mapping.
    public var fieldsDropped: [String: Int]

    /// Re-imports whose lineage already has an ACTIVE drawer with
    /// byte-identical content. No supersession, no UUID rotation.
    public var drawersSkippedUnchanged: Int

    /// Re-imports whose lineage was erased (withdrawn) in the estate. The
    /// tombstone is respected; the note is NOT resurrected.
    public var drawersSkippedTombstoned: Int

    /// Refused updates classified on the typed `VerbError.disciplineViolation`,
    /// never by matching text. The cascade is all-or-nothing (LocusKit 3.92.0):
    /// the successor row, its tunnel and its audit roll back, leaving the estate
    /// unchanged. A refused bulk batch is re-run per item: the vault and
    /// MemPalace-through-NoteIR imports re-run its qualified notes, and the
    /// direct palace import (PalaceBridge) re-runs each refused window one frame
    /// at a time. Update refusals count here; new-lineage refusals are plain skips.
    /// The field keeps its name. Never silent (zero-loss invariant C-13):
    /// callers must surface this count so a refused update is visible.
    public var drawersSkippedPartialWrite: Int

    /// Number of drawers enqueued for semantic encoding after the import.
    ///
    /// The per-item path (`kit.capture(mode:)`) enqueues each drawer
    /// individually; `enqueuedForEncode` is 0 for those runs.
    public var enqueuedForEncode: Int

    public init(
        drawersWritten: Int = 0,
        drawersUpdated: Int = 0,
        tunnelsCreated: Int = 0,
        itemsSkipped: Int = 0,
        fdcClassified: Int = 0,
        fdcUnclassified: Int = 0,
        fieldsDropped: [String: Int] = [:],
        drawersSkippedUnchanged: Int = 0,
        drawersSkippedTombstoned: Int = 0,
        drawersSkippedPartialWrite: Int = 0,
        enqueuedForEncode: Int = 0
    ) {
        self.drawersWritten = drawersWritten
        self.drawersUpdated = drawersUpdated
        self.tunnelsCreated = tunnelsCreated
        self.itemsSkipped = itemsSkipped
        self.fdcClassified = fdcClassified
        self.fdcUnclassified = fdcUnclassified
        self.fieldsDropped = fieldsDropped
        self.drawersSkippedUnchanged = drawersSkippedUnchanged
        self.drawersSkippedTombstoned = drawersSkippedTombstoned
        self.drawersSkippedPartialWrite = drawersSkippedPartialWrite
        self.enqueuedForEncode = enqueuedForEncode
    }
}
