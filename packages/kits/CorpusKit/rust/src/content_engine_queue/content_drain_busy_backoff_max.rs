// content_drain_busy_backoff_max.rs: `CONTENT_DRAIN_BUSY_BACKOFF_MAX`, the ceiling
// of the busy-store pause.

use super::*;

/// Ceiling of the busy backoff. The pause doubles on every consecutive busy
/// pass (50, 100, 200, ... ms) and stops at 2 s: a writer that holds the lock
/// for whole seconds (a large import batch) is polled twice a second at most,
/// while a drain that has been waiting a long time still resumes within 2 s of
/// the lock clearing.
pub const CONTENT_DRAIN_BUSY_BACKOFF_MAX: Duration = Duration::from_secs(2);
