use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use super::{EstateHost, EstateHostStatus};

impl EstateHost {
    /// The UUID of the estate this host serves.
    pub fn estate_id(&self) -> uuid::Uuid {
        self.estate.estate_id
    }

    /// A view of this host's duty state and its estate, which keeps reading after
    /// the host moves or stops. See `EstateHostStatus`.
    pub fn status(&self) -> EstateHostStatus {
        EstateHostStatus {
            estate_id: self.estate.estate_id,
            estate_name: self.estate.estate_name.clone(),
            backend: self.estate.backend,
            handle: self.estate.handle,
            coord: Arc::clone(&self.estate.coord),
            duty: Arc::clone(&self.duty),
        }
    }

    /// Worker threads alive right now. The governor and the matrix launch
    /// thread are not counted.
    pub fn live_worker_count(&self) -> usize {
        self.live.load(Ordering::SeqCst)
    }

    /// The shared live-worker counter. It stays readable after the host is
    /// dropped, which is how a caller observes that `Drop` joined everything.
    pub fn live_worker_counter(&self) -> Arc<AtomicUsize> {
        Arc::clone(&self.live)
    }
}
