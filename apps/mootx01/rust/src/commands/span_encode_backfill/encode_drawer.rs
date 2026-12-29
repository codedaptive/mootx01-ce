//! commands/span_encode_backfill/encode_drawer.rs — one drawer: cut spans, encode, quantise to int8,
//! write the span rows.

use corpus_kit::encoder::spanner;
use corpus_kit::encoder::{EncoderModelSpec as EncoderSpec, SpanEncoder};
use genius_locus_kit::span_content_version::span_content_version;
use substrate_kernel::int8_vec;
use synapsekit::{SpanVectorInput, VectorStore};

pub(super) fn encode_drawer(
    drawer: &locus_kit::drawer::Drawer,
    spec: &EncoderSpec,
    encoder: &dyn SpanEncoder,
    vectors: &VectorStore,
    model_id: &str,
    model_version: &str,
    now_millis: i64,
) -> Result<usize, super::upgrade::StepCause> {
    let words = spanner::words(&drawer.content);
    let bounds = spanner::spans(
        words.len(),
        spec.window_words,
        spec.overlap_divisor,
        spec.max_spans,
    );
    let texts: Vec<String> = bounds
        .iter()
        .map(|(start, end)| words[*start..*end].join(" "))
        .collect();
    let text_refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    let floats = encoder
        .encode_spans(&text_refs)
        .map_err(super::upgrade::StepCause::owner_debug)?;
    let content_version = span_content_version(&drawer.content);
    let inputs: Vec<SpanVectorInput> = floats
        .iter()
        .enumerate()
        .map(|(index, vector)| {
            let (q, scale) = int8_vec::quantize(vector);
            SpanVectorInput {
                index: index as u32,
                int8: q,
                scale,
                start_word: bounds[index].0,
                end_word: bounds[index].1,
                content_version: content_version.clone(),
            }
        })
        .collect();
    vectors
        .write_span_vectors(
            drawer.id.as_str(),
            model_id,
            model_version,
            &inputs,
            now_millis,
        )
        .map_err(super::upgrade::StepCause::owner_debug)?;
    Ok(inputs.len())
}
