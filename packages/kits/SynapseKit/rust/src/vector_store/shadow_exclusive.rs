//! The guard a shadow mutation session holds on its storage reference's
//! admission: while it lives ordinary entries are refused, and dropping it
//! closes the session and frees the store.

use super::{ShadowAdmission, ShadowSession};
use std::sync::Arc;

pub(super) struct ShadowExclusive(pub(super) Arc<ShadowAdmission>, pub(super) Arc<ShadowSession>);

impl Drop for ShadowExclusive {
    fn drop(&mut self) {
        self.1.state.lock().unwrap_or_else(|p| p.into_inner()).closed = true;
        self.0.state.lock().unwrap_or_else(|p| p.into_inner()).exclusive = None;
    }
}
