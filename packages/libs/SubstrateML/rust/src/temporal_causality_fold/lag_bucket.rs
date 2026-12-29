// temporal_causality_fold/lag_bucket.rs
//
// `lag_bucket`: Map a minute delta to the smallest lag bucket >= deltaMinutes.

use super::LAG_BUCKETS;

/// Map a minute delta to the smallest lag bucket >= deltaMinutes.
pub fn lag_bucket(minutes: i32) -> i32 {
    for &b in &LAG_BUCKETS {
        if minutes <= b {
            return b;
        }
    }
    // Clamp: values above 128 map to 128. Normally unreachable after
    // the buffer eviction excludes entries > window_minutes apart.
    *LAG_BUCKETS.last().unwrap_or(&128)
}
