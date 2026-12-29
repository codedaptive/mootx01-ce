//! The guard an ordinary entry holds on a storage reference's shadow
//! admission: while it lives no shadow session can take the store, and
//! dropping it releases the entry's count.

use super::ShadowAdmission;
use std::sync::Arc;

pub(crate) struct OrdinaryPermit(pub(super) Arc<ShadowAdmission>);

impl Drop for OrdinaryPermit {
    fn drop(&mut self) {
        self.0.state.lock().unwrap_or_else(|p| p.into_inner()).ordinary -= 1;
    }
}
