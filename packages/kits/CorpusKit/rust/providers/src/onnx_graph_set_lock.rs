//! `OnnxGraphSet::lock`.

use std::sync::MutexGuard;

use super::{GraphState, OnnxGraphSet};

impl OnnxGraphSet {
    /// The state, under its lock (a poisoned lock is taken as it is: no
    /// ONNX call runs under it).
    pub(super) fn lock(&self) -> MutexGuard<'_, GraphState> {
        self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
