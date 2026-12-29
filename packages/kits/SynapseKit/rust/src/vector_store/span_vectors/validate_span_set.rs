//! `validate_span_set`: the shape checks on one span set.

use super::*;

/// One dimension, non-empty vectors, finite scales, unique indexes, ordered
/// word ranges.
pub(super) fn validate_span_set(spans: &[SpanVectorInput], item_id: &str) -> Result<(), SynapseKitError> {
    let Some(first) = spans.first() else { return Ok(()) };
    let dim = first.int8.len();
    if dim == 0 {
        return Err(SynapseKitError::InvalidPayload(format!(
            "write_span_vectors({item_id}): span vectors must not be empty"
        )));
    }
    let mut seen = std::collections::BTreeSet::new();
    for span in spans {
        if span.int8.len() != dim {
            return Err(SynapseKitError::InvalidPayload(format!(
                "write_span_vectors({item_id}): span {} has dim {}, expected {dim}",
                span.index,
                span.int8.len()
            )));
        }
        // The i8 elements cannot be NaN; the scale is a float and a non-finite
        // one dequantises every element to non-finite (SPEC B-13g).
        if !span.scale.is_finite() {
            return Err(SynapseKitError::NonFiniteVector(format!(
                "write_span_vectors({item_id}): span {} has scale {}",
                span.index, span.scale
            )));
        }
        if !seen.insert(span.index) {
            return Err(SynapseKitError::InvalidPayload(format!(
                "write_span_vectors({item_id}): duplicate span index {}",
                span.index
            )));
        }
        if span.end_word < span.start_word {
            return Err(SynapseKitError::InvalidPayload(format!(
                "write_span_vectors({item_id}): span {} has word range [{}, {})",
                span.index, span.start_word, span.end_word
            )));
        }
    }
    Ok(())
}
