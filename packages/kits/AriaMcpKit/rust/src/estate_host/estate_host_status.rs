use std::sync::{Arc, Mutex};

use genius_locus_kit::{EstateCoordinator, EstateHandle};

use super::EstateDutyState;
use crate::estate_registry::EstateStorageBackend;

/// A view of one `EstateHost`'s duty state and the estate it serves, taken with
/// `EstateHost::status`. It owns shared state and does not borrow the host, so it
/// keeps reporting after the host moves to another thread and after the host
/// stops. It also carries the estate's name, backend, handle and coordinator,
/// because a closed estate is no longer in the coordinator's view and the listing
/// still has to name it.
#[derive(Clone)]
pub struct EstateHostStatus {
    pub(crate) estate_id: uuid::Uuid,
    pub(crate) estate_name: String,
    pub(crate) backend: EstateStorageBackend,
    pub(crate) handle: EstateHandle,
    pub(crate) coord: Arc<Mutex<EstateCoordinator>>,
    pub(super) duty: Arc<Mutex<EstateDutyState>>,
}
