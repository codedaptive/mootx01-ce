//! `StatsStoreReadFailureReport`: the reporter a failed StatsStore read is handed to.

use std::sync::Arc;

/// Receives one message for each StatsStore read that failed where the caller's
/// return type forces a fallback (a failed read must not vanish).
///
/// The message names the read and carries the store's error text. A successful
/// read never calls it. The default, used by the `new` constructors, writes the
/// message to stderr; tests inject a collecting reporter.
pub type StatsStoreReadFailureReport = Arc<dyn Fn(&str) + Send + Sync>;
