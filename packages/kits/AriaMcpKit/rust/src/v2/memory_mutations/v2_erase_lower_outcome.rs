//! `V2EraseLowerOutcome`: what one tombstone lowered to the GLK verb reports.

/// What one tombstone lowered to the GLK verb reports back (LOCUSKIT_SPEC
/// § B-8c).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct V2EraseLowerOutcome {
    /// Lineage siblings within the unlock that were refused (S-3, an id that
    /// is not a UUID, or the gate), lowercased.
    pub refused_sibling_ids: Vec<String>,
    /// Records skipped above the caller's unlock: the target (then 1, and
    /// `tombstoned_count` is 0) or lineage siblings. Never named.
    pub skipped_above_unlock: usize,
    /// Records skipped as not public under the exportable-only posture
    /// (GLK `ExpungeVerbOutcome::skipped_not_exportable`). The Rust door
    /// passes no exportable-only posture, so the production lower reports 0.
    pub skipped_not_exportable: usize,
    /// Records tombstoned: the target and every scrubbed sibling.
    pub tombstoned_count: usize,
}
