//! `ImportReport`: the counts an import run returns.

/// Counts returned by an import run.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ImportReport {
    /// Drawers captured for a lineage not previously present.
    pub drawers_written: usize,

    /// Re-imports that superseded an existing drawer (idempotent update).
    pub drawers_updated: usize,

    /// `.references` tunnels created across all notes (post-dedup).
    pub tunnels_created: usize,

    /// Notes that could not be imported (e.g. empty content under I-5).
    pub items_skipped: usize,

    /// Drawers VaultKit counted as classified from an explicit frontmatter
    /// `udc`. Reflects VaultKit's mapping, not capture-seam classification.
    pub fdc_classified: usize,

    /// Drawers VaultKit counted as unclassified with the `"000"` sentinel.
    /// GeniusLocusKit's capture seam may store a real UDC; this counter
    /// reflects VaultKit's mapping, not the stored drawer's classification.
    pub fdc_unclassified: usize,

    /// Per-field count of imported notes whose value for that `NoteIR`
    /// field did not ride into the substrate (zero-loss invariant C-13:
    /// any dropped field is recorded, never silent). Keys are `NoteIR`
    /// field names; values are how many written/updated notes carried a
    /// non-default value the current mapping does not persist.
    /// Facts and scope land as KG facts; hierarchy lands as the full room path;
    /// tags land as KG facts (subject "tag:<t>", predicate "tagged"); kind != "note"
    /// lands as a KG fact (subject "record:kind", predicate "is"). This map is
    /// empty for every fully-structured note.
    /// `BTreeMap` for deterministic iteration.
    pub fields_dropped: std::collections::BTreeMap<String, usize>,

    /// Re-imports whose lineage already has an ACTIVE drawer with byte-identical
    /// content. No supersession, no UUID rotation — true idempotent no-op.
    pub drawers_skipped_unchanged: usize,

    /// Re-imports whose lineage was previously erased (withdrawn) in the
    /// estate. The tombstone is respected; the note is NOT resurrected.
    pub drawers_skipped_tombstoned: usize,

    /// Refused updates classified on `VerbError::DisciplineViolation`, never
    /// error text. The supersession cascade rolls back the successor row, its
    /// tunnel and its audit (LocusKit 3.92.0), leaving the estate unchanged.
    /// S-38 retries a refused bulk batch per item: the vault and
    /// MemPalace-through-NoteIR paths retry its qualified notes, and the direct
    /// palace path (`palace_bridge`) retries each refused window one frame at a
    /// time. An update refusal counts here; a new-lineage refusal counts in
    /// `items_skipped`.
    /// The field keeps its name; no partial write persists. These refusals are
    /// surfaced in the report and receipt (zero-loss invariant C-13).
    pub drawers_skipped_partial_write: usize,

    /// Number of drawers enqueued for semantic encoding after the import.
    ///
    /// The per-item path (`capture_with_mode(WriteMode::Regular)`) enqueues each
    /// drawer individually, and the sweep skips drawers a live job covers or
    /// the Corpus already holds, so those drawers add 0 to `enqueued_for_encode`.
    ///
    /// A value of 0 means every drawer was already indexed (idempotent
    /// re-import) or already queued, or the estate has no registered Corpus.
    pub enqueued_for_encode: usize,
}
