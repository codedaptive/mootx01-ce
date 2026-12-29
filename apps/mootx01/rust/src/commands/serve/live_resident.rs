//! commands/serve/live_resident.rs — `live_resident`, the live resident an estate's `estate.pid` marker names.

use std::path::Path;

use crate::core::resident_marker::ResidentMarker;

/// The live resident named by the estate's `estate.pid` marker, or None: a
/// live mootx01 process other than us with the marker's pid and start token
/// (`ResidentMarker::names_live_resident`), carrying the port it bound. A
/// missing, unreadable or stale marker is not a resident: the serve then
/// opens the estate directly, whatever daemon answers on the loopback port.
pub(crate) fn live_resident(pid_file: &Path) -> Option<ResidentMarker> {
    ResidentMarker::read(pid_file).filter(|marker| marker.names_live_resident())
}
