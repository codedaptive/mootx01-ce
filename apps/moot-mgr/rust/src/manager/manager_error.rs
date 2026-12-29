/// Errors raised by `MootManager` operations (and by `ResidentHost::start`).
///
/// The binary prints a fatal error through its Display form, with known private paths
/// redacted (`crate::fatal_line`); the Debug form is never printed to stderr or the Event Log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManagerError {
    /// A manager operation was called before `start()` opened the store.
    NotStarted,
    /// A retention window of zero or less was supplied to `set_retention`.
    InvalidRetention,
    /// An I/O failure from the underlying stats store.
    Storage { reason: String },
    ObserverSink { reason: String },
    /// `set_topology_default_view` was given an id that is not a known view.
    UnknownTopologyView,
}
