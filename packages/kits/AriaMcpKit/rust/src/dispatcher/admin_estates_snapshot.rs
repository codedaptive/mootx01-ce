//! `Dispatcher::admin_estates_snapshot`: the GET /api/admin/estates answer, for
//! callers that hold the dispatcher rather than the HTTP lane.

use crate::read_snapshot::ReadSnapshot;

use super::Dispatcher;

impl Dispatcher {
    /// The estates this dispatcher's registry and host roster name, as the open
    /// lane's GET /api/admin/estates answers them: the route returns this
    /// snapshot, so the two are the same bytes. Each duty state is read from the
    /// roster at the moment of the call.
    pub fn admin_estates_snapshot(&self) -> ReadSnapshot {
        crate::read_snapshot::admin_estates_snapshot::admin_estates_snapshot(
            &self.registry,
            &self.estate_hosts,
        )
    }
}
