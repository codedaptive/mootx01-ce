// brain/end_of_day_tournament/tournament_window_seconds.rs — the length of
// the tournament window.

/// Length of the tournament window in seconds: every trace with
/// `recalled_at` in `[now - 24h, now]` takes part. Daily cadence matches the
/// signal's spec.
pub const TOURNAMENT_WINDOW_SECONDS: i64 = 24 * 60 * 60;
