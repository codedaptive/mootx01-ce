//! `host_utc_offset_seconds_at`: the host timezone's offset at an instant,
//! through the platform C library (the unix and windows blocks stay gated as
//! one function).

/// The host timezone's offset, seconds EAST of UTC, in effect at `epoch_secs`.
///
/// This is the only point at which the ledger reaches outside itself, and it
/// is deliberately the narrowest question available: "what was the offset at
/// THIS instant". Day arithmetic and the ambiguous/nonexistent rules are pure
/// Rust in `next_local_midnight_ms`, so the behaviour that matters is testable without touching
/// the host's timezone at all.
///
/// No crate dependency on either platform: both paths are bare `extern "C"`
/// calls into the platform C library.
///
/// - **Unix** (macOS, Linux): POSIX `localtime_r`, whose `tm_gmtoff` is
///   seconds east of UTC directly. `#[repr(C)]` inserts the 4 bytes of
///   alignment padding after `tm_isdst` (i32, at offset 32) so `tm_gmtoff`
///   (i64) lands at offset 40, matching the C ABI on both platforms.
/// - **Windows**: `localtime_r` does not exist in the MSVC CRT (LNK2019).
///   `_localtime64_s` is the replacement; note the
///   REVERSED argument order (result pointer first, then time pointer) and the
///   errno_t return (0 = success). Windows `struct tm` carries no `tm_gmtoff`,
///   so the offset is reconstructed from `_get_timezone` (standard bias,
///   seconds WEST) plus `_get_dstbias` (DST adjustment).
///
/// Failure path on both platforms: return 0 (UTC). A daemon crash inside an
/// unlock request would be worse than a boundary resolved in the wrong zone.
pub(super) fn host_utc_offset_seconds_at(epoch_secs: i64) -> i64 {
    #[cfg(unix)]
    {
        #[repr(C)]
        struct Tm {
            tm_sec: i32,
            tm_min: i32,
            tm_hour: i32,
            tm_mday: i32,
            tm_mon: i32,
            tm_year: i32,
            tm_wday: i32,
            tm_yday: i32,
            tm_isdst: i32,
            tm_gmtoff: i64,     // seconds east of UTC (POSIX extension)
            tm_zone: *const i8, // timezone abbreviation pointer (unused)
        }

        extern "C" {
            // time_t is i64 on all 64-bit POSIX targets (macOS, Linux aarch64/x86_64).
            fn localtime_r(timep: *const i64, result: *mut Tm) -> *mut Tm;
        }

        let mut tm: Tm = unsafe { std::mem::zeroed() };
        let ret = unsafe { localtime_r(&epoch_secs, &mut tm) };
        if ret.is_null() {
            return 0; // system call failed; UTC is a safe fallback
        }
        return tm.tm_gmtoff;
    }

    #[cfg(windows)]
    {
        #[repr(C)]
        struct WinTm {
            tm_sec: i32,
            tm_min: i32,
            tm_hour: i32,
            tm_mday: i32,
            tm_mon: i32,
            tm_year: i32,
            tm_wday: i32,
            tm_yday: i32,
            tm_isdst: i32, // positive = DST in effect; Windows tm ends here (no tm_gmtoff)
        }

        extern "C" {
            // Note: arg order reversed vs POSIX; __time64_t = i64 on MSVC.
            fn _localtime64_s(result: *mut WinTm, time: *const i64) -> i32;
            // Stores seconds WEST of UTC for the local standard timezone.
            // e.g. UTC-5 → 18000; UTC+5 → -18000. `long` = i32 on Windows.
            fn _get_timezone(seconds: *mut i32) -> i32;
            // Stores the DST offset: typically -3600 ("spring forward" = 1 hr ahead).
            fn _get_dstbias(bias: *mut i32) -> i32;
        }

        unsafe {
            let mut tm: WinTm = std::mem::zeroed();
            if _localtime64_s(&mut tm, &epoch_secs) != 0 {
                return 0; // errno_t nonzero = failure; UTC is a safe fallback
            }

            let mut tz_west: i32 = 0;
            if _get_timezone(&mut tz_west) != 0 {
                return 0;
            }

            // Apply DST when it is in effect AT THIS INSTANT (tm_isdst comes
            // from the converted time, not from "now"). _get_dstbias is
            // negative for "spring forward", so the effective west offset
            // shrinks by that hour.
            if tm.tm_isdst > 0 {
                let mut dst_bias: i32 = 0;
                if _get_dstbias(&mut dst_bias) == 0 {
                    // Convert seconds WEST → seconds EAST (tm_gmtoff convention).
                    return -i64::from(tz_west + dst_bias);
                }
                // _get_dstbias failed; fall through to the standard-time offset.
            }

            -i64::from(tz_west)
        }
    }

    // Unreachable on our target matrix (macOS, Linux, Windows), but the
    // function must compile on any target. UTC is correct for unknown platforms.
    #[cfg(not(any(unix, windows)))]
    {
        let _ = epoch_secs;
        0
    }
}
