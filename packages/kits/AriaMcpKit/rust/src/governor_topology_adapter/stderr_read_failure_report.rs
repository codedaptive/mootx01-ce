//! `stderr_read_failure_report`: the default StatsStore read-failure reporter.

use std::sync::Arc;

use super::StatsStoreReadFailureReport;

/// The default reporter: one stderr line per failed read (stdout carries only
/// JSON-RPC).
pub(crate) fn stderr_read_failure_report() -> StatsStoreReadFailureReport {
    Arc::new(|message: &str| eprintln!("{message}"))
}
