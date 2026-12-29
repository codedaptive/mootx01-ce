//! `shadow_admission`: the lookup of the controller shared by one storage
//! reference. A child module of `shadow_admission` so it builds the controller
//! with its private `next_epoch` field.

use super::super::shadow_admission_state::ShadowAdmissionState;
use super::ShadowAdmission;
use persistence_kit::Storage;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, Weak};

/// Return the controller shared by all handles of this storage reference.
pub(crate) fn shadow_admission(storage: &Arc<dyn Storage>) -> Arc<ShadowAdmission> {
    static CONTROLLERS: OnceLock<Mutex<HashMap<usize, Weak<ShadowAdmission>>>> = OnceLock::new();
    let mut controllers = CONTROLLERS.get_or_init(|| Mutex::new(HashMap::new()))
        .lock().unwrap_or_else(|p| p.into_inner());
    controllers.retain(|_, controller| controller.strong_count() > 0);
    let key = Arc::as_ptr(storage) as *const () as usize;
    if let Some(controller) = controllers.get(&key).and_then(Weak::upgrade) {
        return controller;
    }
    let controller = Arc::new(ShadowAdmission {
        state: Mutex::new(ShadowAdmissionState::default()),
        next_epoch: std::sync::atomic::AtomicU64::new(1),
    });
    controllers.insert(key, Arc::downgrade(&controller));
    controller
}
