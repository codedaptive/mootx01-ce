use super::onnx_tiny_cpu_engine::onnx_tiny_cpu_engine;
use fact_extraction_kit::FactExtractionError;
use std::path::Path;

pub fn onnx_tiny_teacher_forced_logits(
    package: &Path,
    prefill_tokens: usize,
    sequences: &[(Vec<u32>, Vec<u32>)],
    mut each: impl FnMut(usize, Vec<Vec<f32>>),
) -> Result<(), FactExtractionError> {
    let mut engine = onnx_tiny_cpu_engine(package, prefill_tokens)?;
    for (index, (prompt, continuation)) in sequences.iter().enumerate() {
        if prompt.len() + continuation.len() > engine.geometry.maximum_tokens {
            return Err(FactExtractionError::InvalidRequest("teacher-forced sequence exceeds the cache".into()));
        }
        let mut rows = vec![engine.prefill(prompt)?];
        for (offset, &token) in continuation.iter().enumerate() {
            rows.push(engine.step(token, prompt.len() + offset)?);
        }
        each(index, rows);
    }
    Ok(())
}
