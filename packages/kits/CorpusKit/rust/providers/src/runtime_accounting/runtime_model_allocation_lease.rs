//! `RuntimeModelAllocationLease`: a reserved allocation, released on drop.

use std::sync::Arc;

use super::callbacks::Release;

pub(crate) struct RuntimeModelAllocationLease {
    pub(super) id: String,
    pub(super) release: Arc<Release>,
}

impl Drop for RuntimeModelAllocationLease {
    fn drop(&mut self) {
        (self.release)(self.id.clone());
    }
}
