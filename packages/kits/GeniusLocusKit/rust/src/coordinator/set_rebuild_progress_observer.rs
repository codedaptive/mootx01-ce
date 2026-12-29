//! `EstateCoordinator::set_rebuild_progress_observer`: Register (or clear, with `None`) the host's
//! rebuild progress observer for `handle`.

use super::*;

impl EstateCoordinator {
    /// Register (or clear, with `None`) the host's rebuild progress observer
    /// for `handle`. The resident daemon and the drain command register a
    /// stderr heartbeat; the kit itself never prints.
    pub fn set_rebuild_progress_observer(&self, handle: &EstateHandle, observer: Option<RebuildProgressObserver>) {
        let mut observers = self.rebuild_progress_observers.borrow_mut();
        match observer {
            Some(observer) => { observers.insert(*handle, observer); }
            None => { observers.remove(handle); }
        }
    }
}
