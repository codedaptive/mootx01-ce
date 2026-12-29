// MARK: - ImportOutcome

/// Outcome of importing a single note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportOutcome {
    /// A drawer was captured for a new lineage.
    Written { tunnels_created: usize, fdc_classified: bool },
    /// A re-import superseded the existing drawer for this lineage.
    Updated { tunnels_created: usize, fdc_classified: bool },
    /// The note could not be imported (e.g. empty content would violate I-5);
    /// nothing was written.
    Skipped { reason: String },
    /// Re-import of a note whose lineage exists and content is byte-identical
    /// to the active drawer. No supersession, no UUID rotation — idempotent
    /// no-op.
    SkippedUnchanged,
    /// Re-import of a note whose lineage was previously erased (withdrawn)
    /// in the estate. The tombstone is respected; the note is NOT resurrected.
    SkippedTombstoned,
    /// A typed `VerbError::DisciplineViolation` refused an update to an existing
    /// lineage. The supersession cascade rolls back the successor row, its tunnel
    /// and its audit (LocusKit 3.92.0), leaving the predecessor unchanged. Per-item
    /// outcome accounting counts this in `ImportReport.drawers_skipped_partial_write`
    /// for both the size-gated path and the refused-batch re-run (VaultBridge
    /// and the direct palace import alike), separate from a new-lineage refusal
    /// (`Skipped`). The variant keeps its name; the refused
    /// update leaves no partial write (zero-loss invariant C-13).
    SkippedWithPartialWrite { reason: String },
}
