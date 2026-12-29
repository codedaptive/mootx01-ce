//! Shadow-boundary admission for one storage reference: the shared
//! controller. Its lookup by storage reference is the child module `lookup`;
//! its state is `shadow_admission_state.rs`, the busy refusal text
//! `shadow_busy.rs`, and the two guards it hands out `ordinary_permit.rs` and
//! `shadow_exclusive.rs`.

use super::ordinary_permit::OrdinaryPermit;
use super::shadow_admission_state::ShadowAdmissionState;
use super::shadow_exclusive::ShadowExclusive;
use super::{ShadowSession, SHADOW_BUSY};
use crate::error::SynapseKitError;
use std::sync::{Arc, Mutex};

mod lookup;

pub(crate) use lookup::shadow_admission;

/// Admission follows the storage reference, including claims objects and worker handles.
pub(crate) struct ShadowAdmission {
    pub(super) state: Mutex<ShadowAdmissionState>,
    next_epoch: std::sync::atomic::AtomicU64,
}

impl ShadowAdmission {
    /// Try an ordinary entry without waiting for an exclusive session.
    pub(crate) fn ordinary(self: &Arc<Self>) -> Result<OrdinaryPermit, SynapseKitError> {
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        if state.exclusive.is_some() {
            return Err(SynapseKitError::StoreUnavailable(SHADOW_BUSY.into()));
        }
        state.ordinary += 1;
        Ok(OrdinaryPermit(Arc::clone(self)))
    }

    pub(super) fn check_idle(&self) -> Result<(), SynapseKitError> {
        let state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        if state.ordinary != 0 || state.exclusive.is_some() {
            return Err(SynapseKitError::StoreUnavailable(SHADOW_BUSY.into()));
        }
        Ok(())
    }

    pub(super) fn exclusive(self: &Arc<Self>, session: &Arc<ShadowSession>) -> Result<ShadowExclusive, SynapseKitError> {
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        if state.ordinary != 0 || state.exclusive.is_some() {
            return Err(SynapseKitError::StoreUnavailable(SHADOW_BUSY.into()));
        }
        state.exclusive = Some(Arc::clone(session));
        Ok(ShadowExclusive(Arc::clone(self), Arc::clone(session)))
    }

    pub(super) fn epoch(&self) -> u64 {
        self.next_epoch.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    }
}
