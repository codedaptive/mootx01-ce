// codechi:test rit
use std::path::PathBuf;

use corpus_kit::encoder::{CrossEncoderProfile, EncoderError, EncoderRuntime};
use corpus_kit_providers::onnx_span_inference::{artifact_name_for, OnnxSpanInference};
use corpus_kit_providers::{PairScorerFactory, SpanEncoderFactory};

use super::support::*;

#[test]
fn artifact_names_follow_the_exports() {
    assert_eq!(artifact_name_for("arctic-embed-s-w60"), "ArcticEmbedS");
    assert_eq!(artifact_name_for("minilm-l6-v2-w60"), "MiniLM-L6-v2");
    assert_eq!(artifact_name_for("ms-marco-minilm-l6-cross-v1"), "MsMarcoMinilmL6CrossV1");
    assert_eq!(artifact_name_for("other-model"), "other-model");
    assert_eq!(OnnxSpanInference::artifact_name(&arctic_spec()), "ArcticEmbedS");
}

#[test]
fn a_directory_without_the_graphs_is_model_unavailable_on_the_onnx_runtime() {
    let dir = scratch("nographs");
    let vocab_path = dir.join("vocab.txt");
    // The real vocabulary's digest is the spec's, so the hash check passes
    // and the asset check is what refuses.
    let real = std::env::var_os("MOOT_ONNX_ENCODER_ASSETS").map(|root| PathBuf::from(root).join("arctic-embed-s-w60/vocab.txt"));
    match real.filter(|p| p.is_file()) {
        Some(real) => {
            std::fs::copy(real, &vocab_path).unwrap();
            let spec = arctic_spec();
            match SpanEncoderFactory::make_with_runtime(&spec, &dir, 64, 1, EncoderRuntime::Onnx) {
                Err(EncoderError::ModelUnavailable(reason)) => assert!(reason.contains("ArcticEmbedS"), "{reason}"),
                Err(other) => panic!("expected ModelUnavailable, got {other:?}"),
                Ok(_) => panic!("expected ModelUnavailable, got a loaded encoder"),
            }
            match PairScorerFactory::make_with_runtime(&CrossEncoderProfile::minilm_l6(), &dir, 8, EncoderRuntime::Onnx) {
                Err(EncoderError::ModelUnavailable(reason)) => assert!(reason.contains("MsMarcoMinilmL6CrossV1"), "{reason}"),
                Err(other) => panic!("expected ModelUnavailable, got {other:?}"),
                Ok(_) => panic!("expected ModelUnavailable, got a loaded scorer"),
            }
        }
        None => {
            write_small_vocab(&dir);
            assert!(matches!(
                SpanEncoderFactory::make_with_runtime(&arctic_spec(), &dir, 64, 1, EncoderRuntime::Onnx),
                Err(EncoderError::TokenizerMismatch { .. })
            ));
        }
    }
}
