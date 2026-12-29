//! `EncodeOwedCacheEntry`: One cached unqueued-owed count: the value, when it was computed, and the
//! indexed and blocked counts it was computed from.
//! `ENCODE_OWED_CACHE_TTL`: The longest a computed unqueued-owed count is reused (a change in the
//! indexed or blocked count ends it sooner).

/// One cached unqueued-owed count: the value, when it was computed, and the
/// indexed and blocked counts it was computed from.
pub(super) struct EncodeOwedCacheEntry {
    pub(super) value: usize,
    pub(super) computed_at: std::time::Instant,
    pub(super) indexed: usize,
    pub(super) blocked: usize,
}

/// The longest a computed unqueued-owed count is reused (a change in the
/// indexed or blocked count ends it sooner). A status poll arrives
/// twice a second and the count reads every drawer page (its predicates test
/// bitmaps and `content != ''`, which no index answers), so a poll must stay
/// cheap; the settle gate only needs eventual truth.
pub const ENCODE_OWED_CACHE_TTL: std::time::Duration = std::time::Duration::from_secs(30);
