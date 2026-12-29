/// Minimum seconds a tombstone HLC entry persists in `_fed_sync_meta` before
/// GC may compact it. 90 days = 7 776 000 s.
///
/// This value MUST STRICTLY EXCEED the slot-eviction long window (30 days): a
/// device idle just under the eviction window can
/// return, re-enroll, and pull — and must still find every tombstone minted
/// while it was away, or deleted rows would silently resurrect from its stale
/// local copy. Equality is NOT sufficient (a device evicted at exactly the
/// window boundary could race a GC sweep at the same boundary), so retention
/// is 3× the eviction window. If the eviction window ever changes, this
/// constant must move with it, staying strictly greater.
pub const TOMBSTONE_GC_RETENTION_SECS: i64 = 7_776_000; // 90 days
