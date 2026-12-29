//! core/resident_finding.rs — what the estate's `estate.pid` marker says
//! about a resident serving the estate, kept as the reason rather than a bare
//! yes/no, so the upgrade can tell the operator why it left the daemon
//! running. The Swift port's `ResidentFinding` prints the same lines.

/// The finding for one estate's `estate.pid` marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResidentFinding {
    /// No `estate.pid` in the estate directory.
    MarkerAbsent,
    /// The marker exists but cannot be read or names no positive pid.
    MarkerUnreadable,
    /// The marker names a pid but carries no start token, so it cannot be
    /// proven to name its writer (`ResidentMarker::names_live_resident`).
    MarkerWithoutToken { pid: u32 },
    /// The marker's pid is not a live mootx01 process with its start token.
    NotLive { pid: u32 },
    /// A live resident serves the estate.
    Live { pid: u32 },
}

mod methods;
