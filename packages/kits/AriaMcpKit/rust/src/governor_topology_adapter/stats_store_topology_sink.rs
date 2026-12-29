//! `StatsStoreTopologySink`: the topology sink over a StatsStore, and its constructors.

use std::sync::Arc;

use observer_sink::StatsStore;

use super::{stderr_read_failure_report, StatsStoreReadFailureReport};

/// Implements `GovernorTopologySink` over `observer_sink::StatsStore`.
///
/// `write_topology_snapshot` delegates to `StatsStore::write_topology_snapshot`
/// and returns its error. The three reads cannot return an error through
/// NeuronKit's trait, so each keeps a fixed fallback and hands the error to the
/// reporter once: the fingerprint and the snapshot read as `None` (the governor
/// recomputes), and `is_monitoring_enabled` fails open (`true`) so a transient
/// store failure never freezes the topology duty.
pub struct StatsStoreTopologySink {
    pub(super) store: Arc<StatsStore>,
    pub(super) report: StatsStoreReadFailureReport,
}

impl StatsStoreTopologySink {
    /// Wrap an existing `Arc<StatsStore>`; failed reads are reported to stderr.
    pub fn new(store: Arc<StatsStore>) -> Self {
        Self::with_reporter(store, stderr_read_failure_report())
    }

    /// Wrap an existing `Arc<StatsStore>`; failed reads are handed to `report`.
    pub fn with_reporter(store: Arc<StatsStore>, report: StatsStoreReadFailureReport) -> Self {
        Self { store, report }
    }
}
