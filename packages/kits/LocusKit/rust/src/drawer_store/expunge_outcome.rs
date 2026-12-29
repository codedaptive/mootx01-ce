/// Result of a lineage-wide gated expunge (`expunge_gated`).
///
/// The lineage is read inside the expunge's own transaction (LOCUSKIT_SPEC
/// § 5 B-8b), so every field describes the lineage as the transaction saw it:
/// a sibling filed before it is walked.
///
/// The sensitivity rule (LOCUSKIT_SPEC § B-8c): a record
/// above the caller's unlock (`sensitivity_ceiling`, its tier read up by
/// `AdjectiveSensitivity::from_raw_upward`) is skipped, left byte-identical
/// and counted in `skipped_above_unlock`. It is never named and never an
/// error. A target above the unlock ends the operation: nothing is written,
/// its lineage is not walked, `event` is `None`, `scrubbed_ids` is empty and
/// `skipped_above_unlock` is 1.
///
/// The exportable-only posture (`exportable_only`, the ARIA caller's
/// exportable-only setting) is part of the same unlock: under it a record whose
/// exportability is not public (bits 12-17 not exactly 32) is skipped, left
/// byte-identical and counted in `skipped_not_exportable`, never named. A
/// non-public target ends the operation the same way (`skipped_not_exportable`
/// 1, nothing written).
///
/// `refused_sibling_ids` lists lineage members within the unlock that were
/// not tombstoned, in walk order. A sibling is refused for one of three
/// reasons: it was ever accepted (LOCUSKIT_SPEC § S-3 protects the row:
/// accepted now, operational bit 31, or an accepted state in its audit trail);
/// or its id is not a hyphenated UUID, so it has no audit row key
/// (LOCUSKIT_SPEC § 5 B-8b: the target is still tombstoned); or the gate refused the tombstone for
/// another reason (a forbidden combination on a corrupt row). A refused
/// sibling was left byte-identical (content, state, audit trail, and
/// erasure-ledger absence), so a non-empty list, like a non-zero
/// `skipped_above_unlock` or `skipped_not_exportable`, means the tombstone was
/// partial and the caller must not assume the whole lineage was tombstoned.
///
/// `scrubbed_ids` is the target, then every sibling the expunge scrubbed
/// (gated and tombstoned, or already tombstoned and re-zeroed), in walk
/// order. It is the set a caller fans its cross-kit deletes out over; a
/// caller never re-reads the lineage after the expunge to find it.
#[derive(Debug, Clone)]
pub struct ExpungeOutcome {
    /// The target drawer's gate-produced audit event. When `seal_audit` was
    /// true it has already been appended; when false it is carried here for
    /// deferred sealing (§B-2a). `None` when the target was skipped above the
    /// caller's unlock: no event was produced.
    pub event: Option<substrate_lib::verbs::AuditEvent>,
    /// IDs of lineage siblings within the unlock that were not tombstoned
    /// (S-3-, id- or gate-refused), in walk order.
    pub refused_sibling_ids: Vec<String>,
    /// The target, then every sibling scrubbed, in walk order. Empty when the
    /// target was skipped (above the caller's unlock, or not public under the
    /// exportable-only posture).
    pub scrubbed_ids: Vec<String>,
    /// Records skipped because their tier, read up, is above the caller's
    /// unlock: the target (then 1 and nothing else happened) or lineage
    /// siblings. Zero means nothing was skipped.
    pub skipped_above_unlock: usize,
    /// Records within the tier unlock skipped because the caller is
    /// exportable-only and their exportability is not public: the target
    /// (then 1 and nothing else happened) or lineage siblings. Always zero
    /// when `exportable_only` was false.
    pub skipped_not_exportable: usize,
}
