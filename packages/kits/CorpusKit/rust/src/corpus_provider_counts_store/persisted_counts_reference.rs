// persisted_counts_reference.rs: the `PersistedCountsReference` reference-only counts row.

/// Crash-durable, reference-only counts record. Ordinary rows are post-base
/// deltas. `flags` is a bitmap; its subsumed bit
/// (`PersistedCountsReference::FLAG_SUBSUMED`) marks content that a training
/// snapshot included before its delayed queue/direct admission committed, so
/// that admission cannot fold the same canonical content twice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistedCountsReference {
    pub model_id: String,
    pub model_version: String,
    pub content_id: String,
    pub revision: i64,
    pub digest: String,
    /// When the reference was last written, in epoch milliseconds (the caller's
    /// `now_millis`, unconverted).
    pub updated_at_millis: i64,
    /// Bitmap of boolean state; bit assignments are in
    /// `persisted_counts_reference_flags.rs`.
    pub flags: i64,
    /// Sorted SHA-256 digests of genuinely novel terms accumulated across
    /// revisions of this identity since the published provider generation.
    pub growth_term_digests: Vec<String>,
}
