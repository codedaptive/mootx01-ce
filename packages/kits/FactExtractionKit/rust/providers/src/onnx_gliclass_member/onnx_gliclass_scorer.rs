use super::onnx_gliclass_inputs::onnx_gliclass_inputs;
use super::member_inputs;
use crate::gliclass_runtime::{ClassTokenPooling, GliclassWindow, GliclassWindowScorer};
use crate::onnx_graph::onnx_logits;
use model_runtime_kit::RuntimeFailure;
use ort::session::Session;
use ort::value::Tensor;
use std::sync::atomic::{AtomicBool, Ordering};

pub(super) struct OnnxGliclassScorer {
    pub(super) session: Session,
    pub(super) length: usize,
    pub(super) max_labels: usize,
    pub(super) pooling: ClassTokenPooling,
    pub(super) pad: u32,
    pub(super) text_features: bool,
}

impl GliclassWindowScorer for OnnxGliclassScorer {
    fn logits(&mut self, window: &GliclassWindow, cancelled: &AtomicBool) -> Result<Vec<f32>, RuntimeFailure> {
        if cancelled.load(Ordering::Acquire) {
            return Err(RuntimeFailure::Cancelled);
        }
        let planes =
            onnx_gliclass_inputs(window, self.pooling, self.length, self.max_labels, self.pad, self.text_features)?;
        let inputs = member_inputs(self.text_features).iter().copied().zip(planes)
            .map(|(name, plane)| {
                let shape = if name == "label_pool" { vec![1, self.max_labels, self.length] } else { vec![1, self.length] };
                Tensor::from_array((shape, plane)).map(|tensor| (name, tensor))
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| RuntimeFailure::InferenceFailed)?;
        let outputs = self.session.run(inputs).map_err(|_| RuntimeFailure::InferenceFailed)?;
        let mut logits = onnx_logits(outputs.get("logits").ok_or(RuntimeFailure::InferenceFailed)?)?;
        let labels = window.label_spans.len();
        if logits.len() < labels {
            return Err(RuntimeFailure::InferenceFailed);
        }
        logits.truncate(labels);
        Ok(logits)
    }
}
