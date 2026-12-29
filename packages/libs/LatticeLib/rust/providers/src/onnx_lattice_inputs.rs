use half::f16;
use model_runtime_kit::{RuntimeFailure, TokenIdSplit};
use model_runtime_kit_providers::TokenIdSplitF16Planes;

use crate::label_pool::label_pool;
use crate::lattice_class_token_pooling::LatticeClassTokenPooling;
use crate::lattice_classifier_shape::LatticeClassifierShape;
use crate::lattice_classifier_window::LatticeClassifierWindow;
use crate::limits::PAD_TOKEN_ID;

pub(crate) fn onnx_lattice_inputs(
    window: &LatticeClassifierWindow,
    shape: LatticeClassifierShape,
) -> Result<Vec<Vec<f16>>, RuntimeFailure> {
    let length = shape.sequence_length;
    if window.ids.len() > length || window.label_spans.len() > shape.label_capacity {
        return Err(RuntimeFailure::ResourceDenied);
    }
    let ids: Vec<i64> =
        window.ids.iter().copied().chain(std::iter::repeat(PAD_TOKEN_ID)).take(length).map(i64::from).collect();
    let mut planes = TokenIdSplit::Base64.f16_planes(&ids)?;
    planes.push((0..length).map(|index| if index < window.ids.len() { f16::ONE } else { f16::ZERO }).collect());
    let mut pool = label_pool(window, LatticeClassTokenPooling::Average, length);
    pool.resize(shape.label_capacity * length, 0.0);
    planes.push(pool.into_iter().map(f16::from_f32).collect());
    Ok(planes)
}

#[cfg(test)]
#[path = "onnx_lattice_inputs_tests.rs"]
mod tests;
