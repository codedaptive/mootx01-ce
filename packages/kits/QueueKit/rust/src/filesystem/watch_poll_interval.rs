// WATCH_POLL_INTERVAL: the poll cadence of the watch fallback.

use std::time::Duration;

/// Poll cadence for the directory watcher's polling path.
///
/// 200 ms: short enough for near-realtime throughput; long enough that the
/// thread does not spin a core.
///
/// Used by the `poll_watch_loop` helper, which is:
///   - the sole `watch()` implementation when the `watch` feature is disabled.
///   - the runtime fallback when `watch` is enabled but `RecommendedWatcher`
///     setup fails (inotify watch-limit exhausted, unsupported filesystem, etc.).
pub(super) const WATCH_POLL_INTERVAL: Duration = Duration::from_millis(200);
