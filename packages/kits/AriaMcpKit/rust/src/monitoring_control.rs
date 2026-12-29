//! MonitoringControl — injectable monitoring gate for `moot_monitoring_status`.
//!
//! The dispatcher holds the trait; the serve path (`monitoring_control_for`) supplies the
//! concrete `StatsStoreMonitoringControl`, which wraps
//! `observer_sink::StatsStore`. This keeps the dispatcher free of the
//! observer_sink types — the same boundary discipline used for vault tools and
//! sensitivity ledgers.
//!
//! # Unavailable case
//!
//! When no stats store is wired (stdio mode, test harnesses, provision-less
//! contexts), the dispatcher carries `None` for this field. The status read
//! (the `SurfaceRequest::MonitoringStatus` arm of `surface::execute`) reports
//! "unavailable" in that case, and when the read itself fails; it never
//! fabricates a state.
//!
//! # Threading
//!
//! `MonitoringControl: Send + Sync` because it may be shared behind `Arc` across
//! threads in the HTTP server path. `StatsStoreMonitoringControl` satisfies this
//! because `observer_sink::StatsStore` is `Send + Sync`.

mod monitoring_control_trait;
mod stats_store_monitoring_control;
mod stats_store_monitoring_control_monitoring_control;

pub use monitoring_control_trait::MonitoringControl;
pub use stats_store_monitoring_control::StatsStoreMonitoringControl;
