use half::f16;
use model_runtime_kit::RuntimeFailure;
use ort::value::DynValue;

pub(crate) fn onnx_logits(output: &DynValue) -> Result<Vec<f32>, RuntimeFailure> {
    if let Ok((_, values)) = output.try_extract_tensor::<f16>() {
        return Ok(values.iter().map(|value| value.to_f32()).collect());
    }
    let (_, values) = output.try_extract_tensor::<f32>().map_err(|_| RuntimeFailure::InferenceFailed)?;
    Ok(values.to_vec())
}
