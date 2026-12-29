//! `Dispatcher::lattice_snapshot`: the GET /api/lattice answer, for callers that
//! hold the dispatcher rather than the HTTP lane.

use crate::read_snapshot::ReadSnapshot;

use super::Dispatcher;

impl Dispatcher {
    /// The lattice addresses of this dispatcher's default estate, as the open
    /// lane's GET /api/lattice answers them: the route returns this snapshot, so
    /// the two are the same bytes.
    pub fn lattice_snapshot(&self) -> ReadSnapshot {
        crate::read_snapshot::lattice_snapshot::lattice_snapshot(&self.registry)
    }
}
