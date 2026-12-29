//! `OnnxGraphSet`'s reads: its ladder, its placement and whether a GPU list is barred.

use corpus_kit::encoder::ComputePlacement;

use model_runtime_kit::process_policy::gpu_barred;

use crate::model_compute_unit_of::model_compute_unit_of;
use crate::shape_ladder::ShapeLadder;

use super::OnnxGraphSet;

impl OnnxGraphSet {
    pub(super) fn gpu_barred(&self, placement: &ComputePlacement) -> bool {
        gpu_barred(self.refusal_rule, model_compute_unit_of(placement.unit), (self.refused_in_process)())
    }

    /// The shapes the asset carries.
    pub fn ladder(&self) -> &ShapeLadder {
        &self.ladder
    }

    /// Where the sessions run.
    pub fn placement(&self) -> ComputePlacement {
        self.lock().placement.clone()
    }

    pub fn input_names(&self) -> &[String] {
        &self.input_names
    }

    pub fn output_shape(&self, name: &str) -> Option<&[i64]> {
        self.output_shapes.iter().find(|(declared, _)| declared == name).map(|(_, shape)| shape.as_slice())
    }
}
