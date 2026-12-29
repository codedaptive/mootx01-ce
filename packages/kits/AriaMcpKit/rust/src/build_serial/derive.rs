//! `derive`: the build serial for the running executable, with its calendar helpers.

use std::time::UNIX_EPOCH;

/// Derive the build serial for the currently running executable.
///
/// See the `build_serial` module documentation for the full derivation contract
/// and the `MOOTX01_BUILD_SERIAL` override.
pub fn derive() -> String {
    // 1. Env override wins unconditionally.
    let env_override = std::env::var("MOOTX01_BUILD_SERIAL").unwrap_or_default();
    if !env_override.is_empty() {
        return env_override;
    }

    // 2. Derive from the running executable's mtime + size.
    let exe_path = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => return "unknown".to_owned(),
    };

    let meta = match std::fs::metadata(&exe_path) {
        Ok(m) => m,
        Err(_) => return "unknown".to_owned(),
    };

    let mtime_secs: u64 = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let file_size: u64 = meta.len();

    // Compact mtime: yyyyMMddHHmmss in UTC (14 chars, sortable, human-readable).
    // Computed from mtime_secs using calendar arithmetic — no external crate needed.
    let compact = seconds_to_yyyymmddhhmmss(mtime_secs);

    // 8-hex fingerprint: lower 32 bits of (mtime_seconds XOR file_size).
    // Changes on every relink (mtime advances; size varies with code delta).
    let fingerprint: u32 = (mtime_secs ^ file_size) as u32;
    let hex = format!("{:08x}", fingerprint);

    format!("{}/{}", compact, hex)
}

/// Convert a Unix timestamp (seconds since 1970-01-01 00:00:00 UTC) to
/// the compact `yyyyMMddHHmmss` string used in the build serial.
///
/// Uses calendar arithmetic so no external crate is required. The
/// Gregorian calendar rules (leap years, month lengths) are implemented
/// inline. Returns `"00000000000000"` on any arithmetic failure.
fn seconds_to_yyyymmddhhmmss(secs: u64) -> String {
    let s_in_day = (secs % 86400) as u32;
    let h = s_in_day / 3600;
    let m = (s_in_day % 3600) / 60;
    let s = s_in_day % 60;

    // Days since 1970-01-01 (the Unix epoch).
    let total_days = (secs / 86400) as u32;

    // Gregorian calendar: walk from year 1970 upward.
    let mut year = 1970u32;
    let mut remaining = total_days;
    loop {
        let days_in_year = if is_leap(year) { 366 } else { 365 };
        if remaining < days_in_year {
            break;
        }
        remaining -= days_in_year;
        year += 1;
    }

    let month_days: [u32; 12] = [
        31,
        if is_leap(year) { 29 } else { 28 },
        31, 30, 31, 30, 31, 31, 30, 31, 30, 31,
    ];
    let mut month = 1u32;
    for &days in &month_days {
        if remaining < days {
            break;
        }
        remaining -= days;
        month += 1;
    }
    let day = remaining + 1;

    format!(
        "{:04}{:02}{:02}{:02}{:02}{:02}",
        year, month, day, h, m, s
    )
}

/// Returns true if `year` is a Gregorian leap year.
fn is_leap(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

#[cfg(test)]
mod derive_tests;
