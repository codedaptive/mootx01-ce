//! `RegistryFlipWindow`: `Drop`, which closes the window. A child module so it
//! reads the window's private `state` field.

use super::RegistryFlipWindow;

impl Drop for RegistryFlipWindow<'_> {
    fn drop(&mut self) {
        // A poisoned lock is recovered: the window must close even when the
        // panic that is unwinding poisoned it.
        let mut hot = self.state.lock().unwrap_or_else(|p| p.into_inner());
        hot.registry_flips_open -= 1;
        hot.registry_flip_epoch = hot.registry_flip_epoch.wrapping_add(1);
    }
}
