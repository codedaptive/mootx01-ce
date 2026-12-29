//! `ResidentClock`: the resident service's injected clock.

use std::sync::Arc;

/// The clock the resident service is given at its boundary (S-544). It returns
/// the current instant in epoch milliseconds. The service takes the instant of
/// every record, import and receipt it writes from this clock and never reads
/// the wall clock.
pub type ResidentClock = Arc<dyn Fn() -> i64 + Send + Sync>;
