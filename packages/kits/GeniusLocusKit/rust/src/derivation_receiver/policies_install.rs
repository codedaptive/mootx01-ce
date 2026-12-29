//! `DerivationReceiverPolicies` sync wiring: the post-apply hook and the recovery pass.

use crate::{EstateCoordinator, EstateHandle};
use std::sync::Arc;
use super::{DerivationReceiverPolicies, DerivationReceiverReport};

impl DerivationReceiverPolicies {
    /// Bind local approved metadata to the transport's nonfatal post-apply hook.
    /// Call recover independently at enable and every ambient sync beat.
    pub fn install(&self, mut manifest: convergence_kit::SyncManifest,
        coordinator: Arc<std::sync::Mutex<EstateCoordinator>>, handle: EstateHandle)
        -> convergence_kit::SyncManifest {
        let previous = manifest.post_apply_integrity_hook.take();
        let policies = self.clone();
        manifest.post_apply_integrity_hook = Some(Arc::new(move |batch| {
            if let Some(hook) = &previous { hook(batch)?; }
            let coordinator = coordinator.lock().map_err(|_| convergence_kit::SyncError::TransportFailure {
                detail: "derivation receiver coordinator lock poisoned".into() })?;
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default().as_millis().min(i64::MAX as u128) as i64;
            policies.recover(&coordinator,&handle,now)
                .map_err(|detail|convergence_kit::SyncError::TransportFailure {detail})?;
            Ok(())
        }));
        manifest
    }
    pub fn recover(&self, coordinator: &EstateCoordinator, handle: &EstateHandle, now_millis: i64)
        -> Result<DerivationReceiverReport,String> {
        coordinator.reconcile_derived_artifacts(handle,64,now_millis,self)
    }
}
