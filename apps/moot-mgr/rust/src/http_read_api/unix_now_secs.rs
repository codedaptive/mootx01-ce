//! `unix_now_secs`: the wall clock, read only at the HTTP boundary.

/// The current Unix time in seconds (f64). Used only at the HTTP/read boundary
/// for snapshot timestamps + uptime — NOT inside any engine (the engines take an
/// explicit `now`). The read plane may read the clock; determinism applies to
/// the store engines, which receive computed values.
pub(super) fn unix_now_secs() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}
