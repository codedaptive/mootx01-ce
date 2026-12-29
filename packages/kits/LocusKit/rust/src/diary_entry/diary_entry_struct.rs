/// A first-person record written by an agent.
// `Eq` and `Hash` cannot be derived because `reward: Option<f64>` does not
// implement them (f64 is not Hash). `PartialEq` is sufficient for test
// assertions and is retained.
#[derive(Debug, Clone, PartialEq)]
pub struct DiaryEntry {
    /// Stable identifier supplied by the caller.
    pub id: String,

    /// Name of the agent that wrote this entry.
    pub agent_name: String,

    /// The entry text. Verbatim, no transformation.
    pub entry: String,

    /// Free-form topic tag. Used by callers to group entries by
    /// session, project, or theme; LocusKit does not validate.
    pub topic: String,

    /// Wing this entry is filed under. Conventionally
    /// `wing_<agent_name>`; not enforced here.
    pub wing: String,

    /// Room within the wing. Conventionally `"diary"`; not enforced
    /// here.
    pub room: String,

    /// When the entry was written. Epoch seconds in the Rust port; the
    /// SQLite column is TEXT ISO8601 per the fleet rule.
    pub filed_at: i64,

    /// Identifier of the embedding model that produced (or will
    /// produce) the vector for this entry.
    pub embedding_model_id: String,

    /// When this entry was tombstoned, if it has been. Reserved for
    /// the Rev 2.0 soft-delete workflow.
    pub tombstoned_at: Option<i64>,

    /// Batch identifier used for receipt-based rollback of a
    /// tombstone. Reserved for the Rev 2.0 soft-delete workflow.
    pub removed_by_batch: Option<String>,

    /// Operational bitmap encoding `DiaryEventClass` (bits 0–3),
    /// `DiarySeverity` (bits 4–6), `DiaryActorClass` (bits 7–9),
    /// `DiaryBatchMembership` (bits 10–12), and `requires_followup`
    /// (bit 13) per spec § 5.6. Bits 14–63 reserved. Defaults to 0
    /// (capture / trace / user / standalone / informational). Decoded
    /// via the accessors in `diary_operational/diary_entry_accessors.rs`.
    pub operational_bitmap: i64,

    /// Explicit quality signal assigned at write time — the
    /// `DiaryEntry.reward` field behind the explicit reward source of
    /// NEURONKIT_SPEC § 9 C-15. When `Some(v)`, `v` is a score in `[0, 1]`
    /// supplied by the caller (user rating, model confidence, etc.). When
    /// `None` the dreaming daemon falls back to the implicit
    /// `RecallTraceItem.used` source. Stored as REAL nullable in SQLite.
    pub reward: Option<f64>,

    /// Human-readable provenance tag for how `reward` was derived.
    /// Examples: `"user-rating"`, `"model-confidence"`. `None` when
    /// `reward` is `None`. Stored as TEXT nullable.
    pub reward_provenance: Option<String>,
}
