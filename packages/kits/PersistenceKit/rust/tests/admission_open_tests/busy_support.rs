//! Setup for the busy-timeout cases (`test-support`): the out-of-range values, their clamp and the panic catcher.

use super::*;

/// Busy timeouts no conversion may trap on: negative, NaN, both infinities,
/// a huge value, and one just past `i32::MAX` milliseconds (2,147,484 s). Each
/// port clamps them (not a positive number: no wait; at or past `i32::MAX`
/// milliseconds: `i32::MAX`) instead of panicking.
#[cfg(feature = "test-support")]
pub(super) const OUT_OF_RANGE_BUSY_TIMEOUTS: [f64; 6] =
    [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1e300, 2_147_484.0];

/// The milliseconds `PRAGMA busy_timeout` must read back for `busy` (one of
/// `OUT_OF_RANGE_BUSY_TIMEOUTS`): 0 for a value that is not a positive
/// number, `i32::MAX` for one at or past the ceiling. The Swift twin
/// (`BusyTimeoutBoundsTests`) reads the same values back.
#[cfg(feature = "test-support")]
pub(super) fn clamped_busy_millis(busy: f64) -> i64 {
    if busy > 0.0 {
        i64::from(i32::MAX)
    } else {
        0
    }
}

/// Assert `storage`'s own connection reports the clamped busy timeout for
/// `busy`; `step` names the open path.
#[cfg(feature = "test-support")]
pub(super) fn assert_busy_clamped(storage: &SqliteStorage, busy: f64, step: &str) {
    assert_eq!(
        storage.busy_timeout_millis(),
        Ok(clamped_busy_millis(busy)),
        "{step}: the effective busy timeout for {busy:?} s"
    );
}

/// `config` with its busy timeout replaced by `busy`.
#[cfg(feature = "test-support")]
pub(super) fn with_busy(mut config: EstateConfiguration, busy: f64) -> EstateConfiguration {
    if let BackendConfiguration::Sqlite { busy_timeout_secs, .. } = &mut config.backend {
        *busy_timeout_secs = busy;
    }
    config
}

/// Run `call(busy, index)` for every out-of-range busy timeout, catching
/// panics, and return one line per value whose call panicked (a trap or a
/// failed assertion inside `call`), naming the value and the panic text.
#[cfg(feature = "test-support")]
pub(super) fn panicking_busy_timeouts(call: impl Fn(f64, usize)) -> Vec<String> {
    OUT_OF_RANGE_BUSY_TIMEOUTS
        .iter()
        .enumerate()
        .filter_map(|(index, &busy)| {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| call(busy, index))).err().map(|panic| {
                let text = panic
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default();
                format!("busy {busy:?}: {text}")
            })
        })
        .collect()
}
