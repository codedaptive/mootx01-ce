use std::path::PathBuf;

use corpus_kit::encoder::{EncoderModelSpec, PlacementUnit, Pooling, SpanInference};
use corpus_kit_providers::onnx_span_inference::OnnxSpanInference;
use corpus_kit_providers::{EncoderModelSeed, InferenceShape};

#[test]
#[ignore = "requires MOOT_ONNX_ENCODER_ASSETS and ORT_DYLIB_PATH"]
fn arctic_s_r1_l32_encodes_one_span_on_cpu() {
    let root = std::env::var_os("MOOT_ONNX_ENCODER_ASSETS")
        .expect("MOOT_ONNX_ENCODER_ASSETS must contain arctic-embed-s-w60");
    std::env::var_os("ORT_DYLIB_PATH").expect("ORT_DYLIB_PATH must name the ONNX Runtime library");
    let model_dir = PathBuf::from(root).join("arctic-embed-s-w60");
    assert!(model_dir.is_dir(), "model directory {} must exist", model_dir.display());

    let spec = EncoderModelSpec {
        model_id: EncoderModelSeed::MODEL_ID.to_string(),
        model_version: EncoderModelSeed::MODEL_VERSION.to_string(),
        dim: EncoderModelSeed::DIM,
        query_prefix: EncoderModelSeed::QUERY_PREFIX.to_string(),
        doc_prefix: EncoderModelSeed::DOC_PREFIX.to_string(),
        pooling: Pooling::Cls,
        tokenizer_hash: EncoderModelSeed::TOKENIZER_HASH.to_string(),
        window_words: EncoderModelSeed::WINDOW_WORDS,
        overlap_divisor: EncoderModelSeed::OVERLAP_DIVISOR,
        max_spans: EncoderModelSeed::MAX_SPANS,
        max_sequence: EncoderModelSeed::MAX_SEQUENCE,
    };
    let seam = OnnxSpanInference::load(&spec, &model_dir, PlacementUnit::Cpu)
        .expect("the Arctic S ONNX graph must load on CPU");
    let shapes: Vec<String> = seam.shapes().iter().map(InferenceShape::entrypoint_name).collect();
    assert!(shapes.iter().any(|shape| shape == "r1_l32"), "shapes: {shapes:?}");
    let placement = seam.compute_placement().expect("the ONNX seam must report placement");
    println!("placement: {placement:?}");
    assert_eq!(placement.unit, PlacementUnit::Cpu);
    assert_eq!(placement.provider, "cpu");

    let vectors = seam.pooled_batch(&["the api timeout is 30 seconds"])
        .expect("the Arctic S ONNX graph must encode the span");
    assert_eq!(vectors.len(), 1);
    assert_eq!(vectors[0].len(), EncoderModelSeed::DIM);
    assert!(vectors[0].iter().all(|value| value.is_finite()));
    assert!(vectors[0].iter().any(|value| *value != 0.0));
}
