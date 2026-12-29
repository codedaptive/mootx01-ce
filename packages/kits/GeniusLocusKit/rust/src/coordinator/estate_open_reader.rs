use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use super::EstateCoordinator;
use crate::handle::EstateHandle;

pub(crate) struct EstateOpenReader(Arc<AtomicBool>);

impl EstateOpenReader {
    pub(crate) fn is_open(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

impl EstateCoordinator {
    pub(crate) fn estate_open_reader(&self, handle: &EstateHandle) -> EstateOpenReader {
        EstateOpenReader(self.estate_open_flags.get(handle).cloned().unwrap_or_default())
    }
}
