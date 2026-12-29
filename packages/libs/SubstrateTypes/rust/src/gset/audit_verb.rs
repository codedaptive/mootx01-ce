/// Mutation kinds an `AuditEntry` records. Not the cookbook § 10 nine-verb
/// set; `RowVerb` (row_state/row_verb.rs) is the row automaton's verb type.
#[cfg_attr(feature = "serde-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde-support", serde(rename_all = "camelCase"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AuditVerb {
    /// Wire name `capture`.
    Capture,
    /// Wire name `mutate`.
    Mutate,
    /// Wire name `retract`.
    Retract,
    /// Wire name `sync`.
    Sync,
    /// Wire name `pair`.
    Pair,
    /// Wire name `unpair`.
    Unpair,
    /// Wire name `derive`.
    Derive,
    /// Wire name `decay`.
    Decay,
    /// Wire name `promote`.
    Promote,
    /// Wire name `migrate`; schema migration (cookbook § 16).
    Migrate,        // schema migration (cookbook § 16)
    /// Wire name `dreamCompact`; dreaming-daemon § 15 compaction.
    DreamCompact,   // dreaming-daemon § 15 compaction
}
