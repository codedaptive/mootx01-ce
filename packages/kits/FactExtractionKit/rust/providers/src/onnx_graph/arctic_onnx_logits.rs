use super::{onnx_logits, ARCTIC_INPUTS};
use half::f16;
use model_runtime_kit::{RuntimeFailure, TokenIdSplit};
use model_runtime_kit_providers::TokenIdSplitF16Planes;
use ort::session::Session;
use ort::value::Tensor;

pub(crate) fn arctic_onnx_logits(
    session: &mut Session,
    ids: &[u32],
    pad: u32,
    length: usize,
    output: &str,
) -> Result<Vec<f32>, RuntimeFailure> {
    let inputs = ARCTIC_INPUTS.into_iter().zip(member_planes(ids, pad, length)?)
        .map(|(name, plane)| Tensor::from_array(([1usize, length], plane)).map(|tensor| (name, tensor)))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| RuntimeFailure::InferenceFailed)?;
    let outputs = session.run(inputs).map_err(|_| RuntimeFailure::InferenceFailed)?;
    onnx_logits(outputs.get(output).ok_or(RuntimeFailure::InferenceFailed)?)
}

fn member_planes(ids: &[u32], pad: u32, length: usize) -> Result<Vec<Vec<f16>>, RuntimeFailure> {
    let padded: Vec<i64> = ids.iter().map(|&id| i64::from(id)).chain(std::iter::repeat(i64::from(pad))).take(length).collect();
    let mut planes = TokenIdSplit::Base64.f16_planes(&padded)?;
    planes.push((0..length).map(|index| if index < ids.len() { f16::ONE } else { f16::ZERO }).collect());
    Ok(planes)
}

#[cfg(test)]
#[path = "arctic_onnx_logits_tests.rs"]
mod tests;
