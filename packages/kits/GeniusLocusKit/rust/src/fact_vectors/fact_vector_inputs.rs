// fact_vectors/fact_vector_inputs.rs — a fact's two quantised span rows.

use corpus_kit::encoder::spanner;
use locus_kit::kg_fact::KGFact;
use substrate_kernel::int8_vec;
use synapsekit::SpanVectorInput;

use super::fact_vector_texts;
/// The two span rows for `fact` from the encoder's vectors for
/// `fact_vector_texts`, quantised to int8 with `int8_vec::quantize` (the same
/// quantisation the drawer span rows use). `vectors` must hold exactly two
/// vectors, subject first.
pub(super) fn fact_vector_inputs(fact: &KGFact, vectors: &[Vec<f32>]) -> Vec<SpanVectorInput> {
    fact_vector_texts(fact)
        .iter()
        .zip(vectors.iter())
        .enumerate()
        .map(|(index, (text, vector))| {
            let (q, scale) = int8_vec::quantize(vector);
            SpanVectorInput {
                index: index as u32,
                int8: q,
                scale,
                start_word: 0,
                end_word: spanner::words(text).len(),
                // The source drawer id rides in the content-version slot; see
                // the module header for why it carries no staleness meaning.
                content_version: fact.source_drawer_id.clone(),
            }
        })
        .collect()
}
