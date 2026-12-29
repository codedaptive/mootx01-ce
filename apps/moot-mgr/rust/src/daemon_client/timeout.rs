use std::time::Duration;

/// Total per-request timeout for every daemon probe (3 s), covering connect,
/// request writes, response reads, and completion.
pub(super) const TIMEOUT: Duration = Duration::from_secs(3);
