// autonomic_governor/preference_traces_window_limit.rs
//
// The `PREFERENCE_TRACES_WINDOW_LIMIT` constant.

/// Maximum recall traces consumed per preference cadence tick. Bounded to
/// prevent full-history loads on large estates. The most-recent
/// `PREFERENCE_TRACES_WINDOW_LIMIT` traces (by ascending `recalled_at`)
/// represent the strongest signal for Bradley-Terry fitting; older traces
/// have decayed relevance and are excluded on each cadence tick.
///
/// A full refit over all traces is triggered only on an explicit `reindex`
/// or `dream` call — not on the governor cadence. The maintenance prune
/// cycle bounds total trace retention independently.
pub const PREFERENCE_TRACES_WINDOW_LIMIT: usize = 1_000;
