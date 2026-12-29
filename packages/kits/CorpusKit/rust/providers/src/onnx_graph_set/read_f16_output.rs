//! `read_f16_output`.

use corpus_kit::encoder::EncoderError;

/// Read a fp16 tensor named `name` from `outputs` as `f32`, checking its
/// shape is `expected` and every value finite.
pub fn read_f16_output(outputs: &ort::session::SessionOutputs<'_>, name: &str, expected: &[usize], artifact: &str) -> Result<Vec<f32>, EncoderError> {
    let value = outputs
        .get(name)
        .ok_or_else(|| EncoderError::InferenceFailed(format!("{artifact}: no '{name}' output")))?;
    let (shape, values) = value
        .try_extract_tensor::<half::f16>()
        .map_err(|e| EncoderError::InferenceFailed(format!("{artifact}: '{name}' is not an fp16 tensor ({e}); the asset is not the fp16 export")))?;
    let actual: Vec<usize> = shape.iter().map(|&d| d.max(0) as usize).collect();
    if actual != expected {
        return Err(EncoderError::InferenceFailed(format!("{artifact}: '{name}' is {actual:?}, expected {expected:?}")));
    }
    let floats: Vec<f32> = values.iter().map(|v| v.to_f32()).collect();
    if floats.iter().any(|v| !v.is_finite()) {
        return Err(EncoderError::InferenceFailed(format!("{artifact}: '{name}' holds a non-finite value")));
    }
    Ok(floats)
}
