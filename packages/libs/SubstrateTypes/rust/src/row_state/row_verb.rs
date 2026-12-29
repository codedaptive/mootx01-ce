/// Type-layer closed set of twelve mutations (SUBSTRATETYPES_SPEC §5.4, I-22).
/// Neither the cookbook §9.2 input alphabet nor the §10 nine verbs; no
/// mapping between these sets is defined here.
#[cfg_attr(feature = "serde-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde-support", serde(rename_all = "camelCase"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RowVerb {
    /// Initial creation.
    Capture,
    /// First read after capture.
    Observe,
    /// Edit an existing row.
    Mutate,
    /// User/agent withdraws the row.
    Retract,
    /// Pending → active or active → accepted.
    Promote,
    /// Mark as rejected.
    Reject,
    /// Replaced by a successor.
    Supersede,
    /// Matrix decay below threshold.
    Decay,
    /// TTL elapsed.
    Expire,
    /// Replica disagreement detected.
    Contest,
    /// Disagreement resolved.
    ResolveContest,
    /// Legal-compliance hard delete.
    Tombstone,
}
