use crate::estate_host::EstatePidMarker;
use crate::server::RuntimeEstate;

use super::MountProvenance;

/// One estate to mount beside the default, the marker its host owns, and
/// where the mount came from.
///
/// A mount is served by its own `EstateHost` (governor, duty workers, matrix
/// refresh) but is not addressable from the tool surface: a call naming its
/// UUID is refused exactly as a call naming an unknown estate. See
/// `EstateRegistry::open_mount`.
#[derive(Debug, Clone)]
pub struct EstateMountSpec {
    /// The estate to open, resolved from the estate catalog by the caller.
    pub estate: RuntimeEstate,
    /// The `estate.pid` marker the mount's host writes on start and removes
    /// on stop. `None` writes no marker.
    pub marker: Option<EstatePidMarker>,
    /// Where the mount came from. A skipped mount's stderr line names it from
    /// this and carries the action that removes it.
    pub provenance: MountProvenance,
}
