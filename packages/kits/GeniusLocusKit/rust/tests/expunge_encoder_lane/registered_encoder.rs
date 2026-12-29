// codechi:test rit
use std::sync::Arc;

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, Pooling as EncoderPooling, SpanEncoder};
use locus_kit::encoder_model_store::EncoderModelStore;

use super::support::{
    make_vector_store, open_one, register_corpus, seed_two_drawers_with_span_rows, span_count, ENCODER_MODEL_ID, NOW2,
};

/// A session encoder whose spec names `ENCODER_MODEL_ID`; never invoked
/// (the tests write span rows directly), it only supplies the model id.
struct FakeEncoder {
    spec: EncoderModelSpec,
}

impl FakeEncoder {
    fn new() -> Self {
        FakeEncoder {
            spec: EncoderModelSpec {
                model_id: ENCODER_MODEL_ID.to_string(),
                model_version: "v1".to_string(),
                dim: 4,
                query_prefix: "Q:".to_string(),
                doc_prefix: "D:".to_string(),
                pooling: EncoderPooling::Mean,
                tokenizer_hash: "abc123".to_string(),
                window_words: 3,
                overlap_divisor: 2,
                max_spans: 4,
                max_sequence: 512,
            },
        }
    }
}

impl SpanEncoder for FakeEncoder {
    fn spec(&self) -> &EncoderModelSpec {
        &self.spec
    }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, EncoderError> {
        Ok(vec![0.5, -0.5, 0.25, -0.25])
    }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        Ok(spans.iter().map(|_| vec![0.5, -0.5, 0.25, -0.25]).collect())
    }
}

// ---------------------------------------------------------------------------
// L2: expunge scrubs the span rows under the registered session encoder
// ---------------------------------------------------------------------------

/// The registry holds no row; the registered encoder's spec is the only
/// source of the model id. Twin of Swift
/// `expungeScrubsRegisteredEncoderLaneWithoutRegistryRow`.
#[test]
fn l2_expunge_scrubs_registered_encoder_lane_without_registry_row() {
    let (mut coord, h, storage) = open_one();
    register_corpus(&mut coord, &h);
    let vs = make_vector_store();
    let vs_ref = Arc::clone(&vs);
    coord.register_vector_store(&h, vs);
    coord.register_span_encoder(&h, Arc::new(FakeEncoder::new()));
    let registry_ids: Vec<String> = EncoderModelStore::new(storage)
        .all()
        .expect("registry read")
        .into_iter()
        .map(|r| r.model_id)
        .collect();
    assert!(
        !registry_ids.iter().any(|id| id == ENCODER_MODEL_ID),
        "L2 precondition: the registry holds no row for the session encoder; got {registry_ids:?}"
    );

    let (erase_id, keep_id) = seed_two_drawers_with_span_rows(&coord, &h, &vs_ref);

    coord
        .expunge(&h, &erase_id, "encoder lane test", true, NOW2, locus_kit::adjectives::AdjectiveSensitivity::Elevated, false)
        .expect("expunge");

    assert_eq!(
        span_count(&vs_ref, &erase_id),
        0,
        "expunge must delete the span rows under the registered encoder's model id"
    );
    assert_eq!(span_count(&vs_ref, &keep_id), 2, "a sibling's span rows survive the erase");
}
