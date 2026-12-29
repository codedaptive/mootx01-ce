use std::sync::atomic::{AtomicBool, Ordering};

use half::f16;
use model_runtime_kit::RuntimeFailure;
use ort::session::Session;
use ort::value::Tensor;

use crate::check_onnx_lattice_graph::ONNX_LATTICE_INPUTS;
use crate::lattice_classifier_shape::LatticeClassifierShape;
use crate::lattice_classifier_window::LatticeClassifierWindow;
use crate::lattice_window_scorer::LatticeWindowScorer;
use crate::onnx_lattice_inputs::onnx_lattice_inputs;

pub(crate) struct OnnxLatticeScorer {
    pub(crate) session: Session,
    pub(crate) shape: LatticeClassifierShape,
}

impl LatticeWindowScorer for OnnxLatticeScorer {
    fn logits(
        &mut self,
        window: &LatticeClassifierWindow,
        cancelled: &AtomicBool,
    ) -> Result<Vec<f32>, RuntimeFailure> {
        if cancelled.load(Ordering::Acquire) {
            return Err(RuntimeFailure::Cancelled);
        }
        let length = self.shape.sequence_length;
        let capacity = self.shape.label_capacity;
        let inputs = ONNX_LATTICE_INPUTS
            .into_iter()
            .zip(onnx_lattice_inputs(window, self.shape)?)
            .map(|(name, plane)| {
                let dims = if name == "label_pool" { vec![1, capacity, length] } else { vec![1, length] };
                Tensor::from_array((dims, plane)).map(|tensor| (name, tensor))
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| RuntimeFailure::InferenceFailed)?;
        let outputs = self.session.run(inputs).map_err(|_| RuntimeFailure::InferenceFailed)?;
        let (_, values) = outputs
            .get("logits")
            .ok_or(RuntimeFailure::InferenceFailed)?
            .try_extract_tensor::<f16>()
            .map_err(|_| RuntimeFailure::InferenceFailed)?;
        if values.len() < capacity {
            return Err(RuntimeFailure::InferenceFailed);
        }
        Ok(values[..window.label_spans.len()].iter().map(|value| value.to_f32()).collect())
    }
}
