use std::sync::atomic::AtomicBool;

use model_runtime_kit::RuntimeFailure;

use crate::lattice_classifier_window::LatticeClassifierWindow;

/// The model call behind the runtime: raw logits for one window, one per label
/// span, in label order.
pub trait LatticeWindowScorer: Send {
    fn logits(
        &mut self,
        window: &LatticeClassifierWindow,
        cancelled: &AtomicBool,
    ) -> Result<Vec<f32>, RuntimeFailure>;
}
