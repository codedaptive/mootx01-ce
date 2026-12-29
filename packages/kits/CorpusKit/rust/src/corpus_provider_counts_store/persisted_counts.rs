// persisted_counts.rs: the `PersistedCounts` row type.

/// A persisted provider-counts row: the opaque accumulated-statistics blob plus
/// the metadata that keys it and the two cheap trigger anchors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistedCounts {
    /// The provider model_id the counts were accumulated for.
    pub model_id: String,
    /// The provider model_version the counts were accumulated for.
    pub model_version: String,
    /// The provider-serialized accumulated counts (opaque to this store).
    pub counts: Vec<u8>,
    /// Canonical content identities admitted into this provider generation.
    pub document_count: usize,
    /// Durable, nondecreasing vocabulary-growth anchor.
    pub vocab_size: usize,
    /// When the counts were last persisted, in epoch milliseconds (the caller's
    /// `now_millis`, unconverted). `TypedValue::Timestamp` carries milliseconds, so
    /// the SQLite layer stores it as TEXT ISO8601 with millisecond precision.
    pub updated_at_millis: i64,
}
