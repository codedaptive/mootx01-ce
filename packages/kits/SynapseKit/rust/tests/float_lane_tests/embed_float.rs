// codechi:test rit
//! embed_float: the pooled vector, empty input, the default opt-out.

use super::*;

// ── embed_float ─────────────────────────────────────────────────────────────

#[test]
fn embed_float_returns_pooled_vector() {
    let pooled = vec![0.25_f32, -0.5, 0.75, 1.0];
    let p = pooled.clone();
    let provider = FloatSimHashEmbeddingProvider::new("p", "1", 7, move |_| Ok(p.clone()));
    let out = provider.embed_float("hello").expect("embed_float");
    assert_eq!(out, pooled);
}

#[test]
fn embed_float_empty_input_returns_empty() {
    let provider =
        FloatSimHashEmbeddingProvider::new("p", "1", 7, |_| Ok(vec![1.0_f32, 2.0, 3.0]));
    let out = provider.embed_float("").expect("embed_float");
    assert!(out.is_empty());
}

#[test]
fn embed_float_default_opt_out_errors() {
    // A provider that does NOT override embed_float falls through to the
    // trait default, which returns Err — the float lane is opt-in.
    struct BinaryOnly;
    impl EmbeddingProvider for BinaryOnly {
        fn model_id(&self) -> &str {
            "binary-only"
        }
        fn model_version(&self) -> &str {
            "1"
        }
        fn embed(&self, _text: &str) -> Result<engram_lib::Engram, synapsekit::SynapseKitError> {
            Ok(engram_lib::Engram::ZERO)
        }
    }
    let provider = BinaryOnly;
    assert!(provider.embed_float("anything").is_err());
}
