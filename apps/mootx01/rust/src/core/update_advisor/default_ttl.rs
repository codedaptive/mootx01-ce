//! `DEFAULT_TTL`, the advisory cache lifetime.

use std::time::Duration;

/// Cache lifetime. 24h matches the plugin hook's throttle — one probe
/// per day is fresh enough for release discovery.
pub const DEFAULT_TTL: Duration = Duration::from_secs(24 * 60 * 60);
