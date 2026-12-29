// is_invalidated_counts.rs: `is_invalidated_counts`, the one predicate for the invalidation sentinel.

/// Returns `true` when `bytes` carries the migration-invalidation sentinel —
/// an empty slice meaning "counts cleared by upgrade; rebuild from zero".
///
/// This is the single predicate both the migration writer and the store reader
/// use. Keeping them on one predicate means a future sentinel format change is
/// a single-site edit, and neither end can interpret a different shape
/// independently.
///
/// Deliberate narrow scope: only the empty slice is the sentinel. A non-empty
/// but undecodable blob still propagates `DecodingFailure` loudly, which is the
/// correct response to genuine corruption: swallowing it would convert real
/// on-disk corruption into silent data loss.
pub fn is_invalidated_counts(bytes: &[u8]) -> bool {
    bytes.is_empty()
}
