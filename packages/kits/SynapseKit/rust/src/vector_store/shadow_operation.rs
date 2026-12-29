//! The guard for one running operation inside a shadow mutation session:
//! while it lives the session is in flight, and dropping it clears the flag
//! and wakes a close waiting for the operation to finish.

use super::ShadowSession;
use std::sync::Arc;

pub(crate) struct ShadowOperation {
    pub(super) session: Arc<ShadowSession>,
}

impl Drop for ShadowOperation {
    fn drop(&mut self) {
        self.session.state.lock().unwrap_or_else(|p| p.into_inner()).in_flight = false;
        self.session.finished.notify_all();
    }
}
