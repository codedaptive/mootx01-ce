// codechi:test zit
//! embed_pair: one inference per pair, none for empty input, failures surface.

use super::*;

/// `embed_pair` runs the inference closure once and returns both lanes from
/// that one vector: the engram equals `embed`'s and the floats equal
/// `embed_float`'s.
#[test]
fn embed_pair_runs_inference_once() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&calls);
    let provider = FloatSimHashEmbeddingProvider::new("counted", "1.0.0", MINILM_SEED, move |text: &str| {
        counted.fetch_add(1, Ordering::SeqCst);
        Ok(vec![text.len() as f32, 0.25, -0.5, 1.0])
    });

    let (engram, floats) = provider.embed_pair("alpha").expect("embed_pair");
    assert_eq!(calls.load(Ordering::SeqCst), 1, "embed_pair must run inference once");

    assert_eq!(engram, provider.embed("alpha").unwrap(), "embed_pair's engram must equal embed's");
    assert_eq!(floats, provider.embed_float("alpha").unwrap(), "embed_pair's floats must equal embed_float's");
    assert_eq!(floats, vec![5.0, 0.25, -0.5, 1.0]);
}

/// `embed_pair` on the empty string returns `(Engram::ZERO, [])` without
/// running the inference closure, matching `embed` and `embed_float`.
#[test]
fn embed_pair_empty_input_does_not_invoke_inference() {
    let provider = FloatSimHashEmbeddingProvider::new("guarded", "1.0.0", 0xBEEF, |_text: &str| {
        Err("inference must not run for empty input".to_string())
    });
    let (engram, floats) = provider.embed_pair("").expect("embed_pair on empty input");
    assert_eq!(engram, Engram::ZERO);
    assert!(floats.is_empty());
}

/// An inference failure in `embed_pair` surfaces as `EmbeddingFailed`, as it
/// does from `embed`.
#[test]
fn embed_pair_inference_failure_surfaces() {
    let provider = FloatSimHashEmbeddingProvider::new("failing", "1.0.0", 0xBEEF, |_text: &str| {
        Err("model unavailable".to_string())
    });
    match provider.embed_pair("alpha") {
        Err(synapsekit::SynapseKitError::EmbeddingFailed(msg)) => assert_eq!(msg, "model unavailable"),
        other => panic!("expected EmbeddingFailed, got {other:?}"),
    }
}
