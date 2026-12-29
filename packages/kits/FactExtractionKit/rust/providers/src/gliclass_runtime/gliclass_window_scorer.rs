//! `GliclassWindowScorer`: the model call behind the runtime.
use super::GliclassWindow;
use model_runtime_kit::RuntimeFailure;
use std::sync::atomic::AtomicBool;

/// The model call behind the runtime: raw logits for one window, one per label
/// span, in label order.
pub trait GliclassWindowScorer: Send {
    fn logits(&mut self, window: &GliclassWindow, cancelled: &AtomicBool) -> Result<Vec<f32>, RuntimeFailure>;
}
