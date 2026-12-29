use crate::gliclass_runtime::{label_pool, ClassTokenPooling, GliclassWindow};
use half::f16;
use model_runtime_kit::{RuntimeFailure, TokenIdSplit};
use model_runtime_kit_providers::TokenIdSplitF16Planes;

pub(super) fn onnx_gliclass_inputs(
    window: &GliclassWindow,
    pooling: ClassTokenPooling,
    length: usize,
    max_labels: usize,
    pad: u32,
    text_features: bool,
) -> Result<Vec<Vec<f16>>, RuntimeFailure> {
    if window.ids.len() > length || window.label_spans.len() > max_labels {
        return Err(RuntimeFailure::RequestLimitExceeded);
    }
    let ids: Vec<i64> =
        window.ids.iter().copied().chain(std::iter::repeat(pad)).take(length).map(i64::from).collect();
    let mut planes = TokenIdSplit::Base64.f16_planes(&ids)?;
    planes.push((0..length).map(|index| if index < window.ids.len() { f16::ONE } else { f16::ZERO }).collect());
    let mut pool = label_pool(window, pooling, length);
    pool.resize(max_labels * length, 0.0);
    planes.push(pool.into_iter().map(f16::from_f32).collect());
    if text_features {
        let text = window.separator..window.ids.len();
        planes.push((0..length).map(|index| if text.contains(&index) { f16::ONE } else { f16::ZERO }).collect());
    }
    Ok(planes)
}

#[cfg(test)]
#[path = "onnx_gliclass_inputs_tests.rs"]
mod tests;
