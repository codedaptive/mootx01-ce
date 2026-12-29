//! The default timeout for `wait_for_observer_drain`.

use std::time::Duration;

/// The default bound on `wait_for_observer_drain`. It only bounds a failure:
/// the wait returns as soon as every marker entry is queued.
pub const DEFAULT_OBSERVER_DRAIN_TIMEOUT: Duration = Duration::from_secs(30);
