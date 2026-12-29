// brain/span_encode_duty/span_inputs.rs — one drawer's int8 span rows.

use substrate_kernel::int8_vec;
use synapsekit::vector_store::SpanVectorInput;
use crate::span_content_version::span_content_version;

/// The span rows for one drawer from its plan and the vectors the encoder
/// returned for it, quantized to int8.
pub(super) fn span_inputs(content: &str, bounds: &[(usize, usize)], vectors: &[Vec<f32>]) -> Vec<SpanVectorInput> {
    let cv = span_content_version(content);
    bounds
        .iter()
        .zip(vectors.iter())
        .enumerate()
        .map(|(idx, ((start, end), fv))| {
            let (q, scale) = int8_vec::quantize(fv);
            SpanVectorInput {
                index: idx as u32,
                int8: q,
                scale,
                start_word: *start,
                end_word: *end,
                content_version: cv.clone(),
            }
        })
        .collect()
}
