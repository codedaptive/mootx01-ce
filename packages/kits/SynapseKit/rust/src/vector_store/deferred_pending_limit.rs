//! `DEFERRED_PENDING_LIMIT`: the deferred-buffer back-pressure cap.

/// Maximum number of (key, bytes) records that may accumulate in the
/// memory-only deferred pending buffer before an intermediate index rebuild
/// is forced.
///
/// When no sidecar is present, deferred records accumulate in
/// `HotState::deferred_pending_records` until `publish_resident_index` is
/// called. Without this cap, a caller that never calls `publish_resident_index`
/// (or does so only at process exit) could grow the buffer without bound.
///
/// At the cap, `flush_deferred_pending` performs a full merge + index rebuild,
/// clears the buffer, reseeds `deferred_live_keys`, and keeps
/// `deferred_index_active = true` so subsequent appends continue deferring
/// normally. The rebuild is transparent to callers — it does NOT end the
/// deferred-index window.
pub(super) const DEFERRED_PENDING_LIMIT: usize = 50_000;
