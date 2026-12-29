// codechi:test rit
// ProviderSpanEncoder over a fake provider: placement, prefixes, normalisation, order, empty span, wrong dimension.
use std::sync::Mutex;

use corpus_kit::encoder::{EmbeddingProviderSpanInference, EncoderError, ProviderSpanEncoder, SpanEncoder};
use engram_lib::Engram;
use synapsekit::{EmbeddingProvider, SynapseKitError};

use super::support::*;

/// INTERFACE:4669, :4671-4683; Swift spanEncoderReportsTheSeam and providerWithoutPlacement.
#[test]
fn span_encoder_reports_its_inference_placement() {
    use corpus_kit::encoder::{ComputePlacement, PlacementUnit, SpanInference};
    struct Placed;
    impl SpanInference for Placed {
        fn pooled_batch(&self, _: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> { Ok(vec![]) }
        fn compute_placement(&self) -> Option<ComputePlacement> {
            Some(ComputePlacement::fallback(PlacementUnit::Gpu, "gpu", "busy"))
        }
    }
    let placed = ProviderSpanEncoder::new(spec(8, "", ""), Box::new(Placed), 1);
    assert_eq!(placed.compute_placement(), Some(ComputePlacement::fallback(PlacementUnit::Gpu, "gpu", "busy")));
    let plain = ProviderSpanEncoder::new(
        spec(8, "", ""),
        Box::new(EmbeddingProviderSpanInference(FakeProvider { dim: 8, seen: Mutex::new(Vec::new()) })),
        1,
    );
    assert_eq!(plain.compute_placement(), None);
}

#[test]
fn encode_query_applies_prefix_and_normalises() {
    let provider = FakeProvider { dim: 8, seen: Mutex::new(Vec::new()) };
    let encoder = ProviderSpanEncoder::new(
        spec(8, "query: ", "passage: "),
        Box::new(EmbeddingProviderSpanInference(provider)),
        2,
    );
    let v = encoder.encode_query("painting in brazil").expect("encode");
    assert_eq!(v.len(), 8);
    assert!((norm(&v) - 1.0).abs() < 1e-5, "norm {}", norm(&v));
}

#[test]
fn encode_spans_prefixes_each_keeps_order_and_normalises() {
    let seen_handle = std::sync::Arc::new(Mutex::new(Vec::<String>::new()));
    // The provider is moved into the encoder; observe through a second
    // provider instance's recorder is impossible, so record via a shared
    // Arc by wrapping.
    struct Sharing(std::sync::Arc<Mutex<Vec<String>>>, FakeProvider);
    impl EmbeddingProvider for Sharing {
        fn model_id(&self) -> &str { self.1.model_id() }
        fn model_version(&self) -> &str { self.1.model_version() }
        fn embed(&self, t: &str) -> Result<Engram, SynapseKitError> { self.1.embed(t) }
        fn embed_float(&self, t: &str) -> Result<Vec<f32>, SynapseKitError> {
            self.0.lock().unwrap().push(t.to_string());
            self.1.embed_float(t)
        }
    }
    let provider = Sharing(
        seen_handle.clone(),
        FakeProvider { dim: 8, seen: Mutex::new(Vec::new()) },
    );
    let encoder = ProviderSpanEncoder::new(
        spec(8, "query: ", "passage: "),
        Box::new(EmbeddingProviderSpanInference(provider)),
        2,
    );
    let spans = ["one two", "three four", "five"]; // 3 spans, batch 2 → 2 + 1
    let vectors = encoder.encode_spans(&spans).expect("encode");
    assert_eq!(vectors.len(), 3);
    for v in &vectors {
        assert!((norm(v) - 1.0).abs() < 1e-5);
    }
    let seen = seen_handle.lock().unwrap().clone();
    assert_eq!(
        seen,
        vec!["passage: one two", "passage: three four", "passage: five"]
    );
    assert_ne!(vectors[0], vectors[1]);

    let q = encoder.encode_query("x").expect("encode");
    assert_eq!(q.len(), 8);
    assert_eq!(seen_handle.lock().unwrap().last().map(String::as_str), Some("query: x"));
}

#[test]
fn empty_span_is_zero_vector() {
    let provider = FakeProvider { dim: 8, seen: Mutex::new(Vec::new()) };
    let encoder = ProviderSpanEncoder::new(
        spec(8, "", ""),
        Box::new(EmbeddingProviderSpanInference(provider)),
        64,
    );
    let vectors = encoder.encode_spans(&[""]).expect("encode");
    assert_eq!(vectors, vec![vec![0.0; 8]]);
}

#[test]
fn wrong_seam_dimension_is_inference_failed() {
    let provider = FakeProvider { dim: 8, seen: Mutex::new(Vec::new()) };
    let encoder = ProviderSpanEncoder::new(
        spec(9, "", ""),
        Box::new(EmbeddingProviderSpanInference(provider)),
        64,
    );
    match encoder.encode_query("x") {
        Err(EncoderError::InferenceFailed(_)) => {}
        other => panic!("expected InferenceFailed, got {other:?}"),
    }
}
