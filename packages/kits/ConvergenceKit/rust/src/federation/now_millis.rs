use super::*;

/// Current wall-clock in milliseconds, passed explicitly into the HLC
/// generator and sampled once at the start of each pull for holds, GC and its
/// receipt. Push still reads the clock through `SyncReceipt::now()`.
pub(super) fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
