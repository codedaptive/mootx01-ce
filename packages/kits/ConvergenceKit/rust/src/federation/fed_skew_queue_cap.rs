/// Maximum number of held entries before oldest-eviction fires (Playground Rule 8).
///
/// When exceeded, the oldest entries by received_at are evicted. An evicted
/// record is not re-requested: the row is refreshed only when the sender writes
/// it again.
pub(super) const FED_SKEW_QUEUE_CAP: usize = 512;
