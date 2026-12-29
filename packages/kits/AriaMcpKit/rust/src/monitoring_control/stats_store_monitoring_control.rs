//! `StatsStoreMonitoringControl`: the StatsStore-backed monitoring control, and its constructors.

use std::sync::Arc;

use crate::governor_topology_adapter::{stderr_read_failure_report, StatsStoreReadFailureReport};

/// Concrete `MonitoringControl` backed by an `observer_sink::StatsStore`.
///
/// Constructed by `monitoring_control_for` from the `http_stats_store` when available.
/// `None` for the store in the `Dispatcher` means this type is never constructed.
/// A failed flag read is handed to the reporter once and reads as `None`
/// (the failure is reported, the fallback is unchanged).
pub struct StatsStoreMonitoringControl {
    pub(super) store: Arc<observer_sink::StatsStore>,
    pub(super) report: StatsStoreReadFailureReport,
}

impl StatsStoreMonitoringControl {
    /// Wrap a stats store; a failed flag read is reported to stderr.
    pub fn new(store: Arc<observer_sink::StatsStore>) -> Self {
        Self::with_reporter(store, stderr_read_failure_report())
    }

    /// Wrap a stats store; a failed flag read is handed to `report`.
    pub fn with_reporter(
        store: Arc<observer_sink::StatsStore>,
        report: StatsStoreReadFailureReport,
    ) -> Self {
        Self { store, report }
    }
}
