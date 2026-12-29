use super::InvertedIndexStore;
use std::sync::{Arc, PoisonError};

impl InvertedIndexStore {
    pub fn seam_set_aside_build_hold(&self, hold: Option<Arc<dyn Fn() + Send + Sync>>) {
        *self.aside_build_hold.lock().unwrap_or_else(PoisonError::into_inner) = hold;
    }
}
