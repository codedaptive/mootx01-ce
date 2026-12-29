// invalidated_counts_sentinel.rs: `INVALIDATED_COUNTS_SENTINEL`, the migration's empty-blob invalidation marker.

// ─── Migration-invalidation sentinel ─────────────────────────────────────────
//
// The upgrade migration (`corpus_counts_migration_core` in apps/mootx01) zeroes
// the `counts` column to signal that the opaque per-provider accumulator is no
// longer valid (the new schema uses integer-keyed term pairs; the old blob
// format cannot be reused). The migration cannot:
//   • synthesise a new per-provider header — it operates on a provider-agnostic
//     column and carries no per-provider codec;
//   • delete the row — `doc_count` / `vocab_size` are monotone anchors the
//     migration is contractually required to preserve.
//
// An empty blob is therefore the defined "counts invalidated, rebuild from zero"
// signal. Callers that see `Ok(false)` from `restore_counts_into` already treat
// it as "start from zero". The counts are rebuilt when a train attempt runs:
// it reads the sentinel as a restore miss (`restore_misses`) and retrains that
// slot from the corpus, forced or not.
//
// `INVALIDATED_COUNTS_SENTINEL` and `is_invalidated_counts` are the single shared
// contract. Both the migration writer and the store reader go through this one
// predicate so they cannot drift independently. If the sentinel format ever
// changes (e.g. to carry a 4-byte magic header), this is the only edit site.

/// The byte value written by the counts migration to mark a row whose opaque
/// provider blob has been invalidated.
///
/// The migration writes an empty blob because:
///   1. It cannot synthesise a per-provider header (the column is opaque).
///   2. It cannot delete the row (the `doc_count`/`vocab_size` monotone anchors
///      must survive).
///
/// Readers call `is_invalidated_counts` on the raw `counts` bytes and return
/// `Ok(false)` — "nothing stored, start from zero" — before touching any provider.
pub const INVALIDATED_COUNTS_SENTINEL: &[u8] = &[];
