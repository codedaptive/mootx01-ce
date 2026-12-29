//! `StatsStoreTopologySink` — AriaMcpKit's `GovernorTopologySink` adapter.
//!
//! Bridges `neuron_kit::governor_topology_sink::GovernorTopologySink` (the
//! injection seam in the substrate kit) and `observer_sink::StatsStore` (the
//! host-layer telemetry store). NeuronKit cannot import observer_sink (that
//! would invert the layering: AriaMcpKit depends on NeuronKit, not the
//! reverse); this adapter, which lives in AriaMcpKit, owns that boundary.
//!
//! # Usage
//!
//! In `estate_host/estate_host_launch.rs` (`EstateHost::launch`), when the host config carries a
//! stats store:
//! ```ignore
//! let sink: Box<dyn GovernorTopologySink> =
//!     Box::new(StatsStoreTopologySink::new(Arc::clone(&store)));
//! let governor = AutonomicGovernor::new_with_topology_sink(
//!     coord, handle, Some(sink));
//! ```

mod stats_store_read_failure_report;
mod stats_store_topology_sink;
mod stats_store_topology_sink_governor_topology_sink;
mod stderr_read_failure_report;

pub use stats_store_read_failure_report::StatsStoreReadFailureReport;
pub use stats_store_topology_sink::StatsStoreTopologySink;
pub(crate) use stderr_read_failure_report::stderr_read_failure_report;
