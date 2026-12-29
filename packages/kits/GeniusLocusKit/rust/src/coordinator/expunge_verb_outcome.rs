//! `ExpungeVerbOutcome`: Outcome of one composed expunge verb call (SPEC B-8b).

/// Outcome of one composed expunge verb call (SPEC B-8b).
///
/// The storage layer skips records above the caller's unlock (LOCUSKIT_SPEC
/// § B-8c: counted, never named, never an error) and refuses some lineage
/// siblings within it (ever accepted (LocusKit S-3), an id that is not a hyphenated
/// UUID, or refused by the gate (a corrupt row only)), preserving every one of
/// them byte-identical. This type carries both to the verb's caller: a
/// tombstone that skipped or refused a record is not a full success, and a
/// layer that summarises it as one is the defect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpungeVerbOutcome {
    /// IDs of lineage members within the caller's unlock that the storage
    /// expunge refused to tombstone (ever accepted (LocusKit S-3), an id that is not a
    /// hyphenated UUID, or refused by the gate (a corrupt row only)), in walk
    /// order. Those members keep their content AND their vectors, remain
    /// recallable, and were never ledgered.
    pub refused_sibling_ids: Vec<String>,
    /// Records skipped because their tier, read up, is above the caller's
    /// unlock: the target (then 1, and `tombstoned_count` is 0) or lineage
    /// siblings. Skipped records are untouched and never named.
    pub skipped_above_unlock: usize,
    /// Records within the tier skipped because the caller is exportable-only
    /// (`exportable_only`) and their exportability is not public: the target
    /// (then 1, and `tombstoned_count` is 0) or lineage siblings. Untouched and
    /// never named; zero when the call was not exportable-only.
    pub skipped_not_exportable: usize,
    /// Records tombstoned: the target and every scrubbed sibling (LocusKit
    /// `ExpungeOutcome::scrubbed_ids.len()`). Zero when the target was skipped.
    pub tombstoned_count: usize,
}
