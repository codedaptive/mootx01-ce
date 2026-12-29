use std::path::PathBuf;

use corpus_kit::encoder::{EncoderModelSpec, PlacementUnit, Pooling, SpanInference};
use corpus_kit_providers::onnx_span_inference::OnnxSpanInference;
use corpus_kit_providers::onnx_tokenizer::OnnxTokenizer;
use corpus_kit_providers::{EncoderModelSeed, InferenceShape};
use serde::Deserialize;

use crate::cosine::cosine;

#[derive(Deserialize)]
struct Fixture {
    source: String,
    texts: Vec<String>,
    ids: Vec<Vec<u32>>,
    pooled_f16_bits: Vec<Vec<u16>>,
}

#[test]
#[ignore = "requires MOOT_ONNX_ENCODER_ASSETS and ORT_DYLIB_PATH"]
fn vea_three_plane_graph_matches_lab_vectors() {
    let model_id = "VEA-arctic-s-onnx-fp16-hilo-r5";
    let root = std::env::var_os("MOOT_ONNX_ENCODER_ASSETS")
        .expect("MOOT_ONNX_ENCODER_ASSETS must contain VEA-arctic-s-onnx-fp16-hilo-r5");
    std::env::var_os("ORT_DYLIB_PATH").expect("ORT_DYLIB_PATH must name the ONNX Runtime library");
    let model_dir = PathBuf::from(root).join(model_id);
    assert!(model_dir.is_dir(), "model directory {} must exist", model_dir.display());
    let fixture: Fixture = serde_json::from_str(include_str!("../fixtures/vea_arctic_s_three_plane.json"))
        .expect("the extracted VEA reference fixture must be valid JSON");
    println!("fixture source: {}", fixture.source);
    assert_eq!(fixture.texts.len(), 4);
    assert_eq!(fixture.ids.len(), 4);
    assert_eq!(fixture.pooled_f16_bits.len(), 4);
    assert_eq!(EncoderModelSeed::MAX_SEQUENCE, 512);
    let spec = EncoderModelSpec {
        model_id: model_id.to_string(),
        model_version: EncoderModelSeed::MODEL_VERSION.to_string(),
        dim: 384,
        query_prefix: EncoderModelSeed::QUERY_PREFIX.to_string(),
        doc_prefix: EncoderModelSeed::DOC_PREFIX.to_string(),
        pooling: Pooling::Cls,
        tokenizer_hash: EncoderModelSeed::TOKENIZER_HASH.to_string(),
        window_words: EncoderModelSeed::WINDOW_WORDS,
        overlap_divisor: EncoderModelSeed::OVERLAP_DIVISOR,
        max_spans: EncoderModelSeed::MAX_SPANS,
        max_sequence: EncoderModelSeed::MAX_SEQUENCE,
    };
    let seam = OnnxSpanInference::load(&spec, &model_dir, PlacementUnit::NeuralEngine)
        .expect("the VEA three-plane graph must load");
    let shapes: Vec<String> = seam.shapes().iter().map(InferenceShape::entrypoint_name).collect();
    assert_eq!(shapes, ["r1_l512"]);
    println!("placement: {:?}", seam.compute_placement());
    let tokenizer = OnnxTokenizer::from_vocabulary(&model_dir.join("vocab.txt"), 512)
        .expect("the VEA vocabulary must load");
    for (i, (text, ids)) in fixture.texts.iter().zip(&fixture.ids).enumerate() {
        assert_eq!(tokenizer.encode(text).expect("text must tokenize"), *ids, "text {i}");
    }
    let texts: Vec<&str> = fixture.texts.iter().map(String::as_str).collect();
    let vectors = seam.pooled_batch(&texts).expect("the VEA three-plane graph must encode all texts");
    assert_eq!(vectors.len(), 4);
    let mut worst = f32::INFINITY;
    for (i, (actual, bits)) in vectors.iter().zip(&fixture.pooled_f16_bits).enumerate() {
        assert_eq!(actual.len(), 384, "text {i}");
        assert_eq!(bits.len(), 384, "reference text {i}");
        let reference: Vec<f32> = bits.iter().map(|&bits| half::f16::from_bits(bits).to_f32()).collect();
        let c = cosine(actual, &reference);
        let d = actual.iter().zip(&reference).map(|(a, b)| (a - b).abs()).fold(0.0_f32, f32::max);
        println!("text {i}: cosine {c:.7} max_abs_diff {d:.6}");
        worst = worst.min(c);
        assert!(c >= 0.9997, "text {i}: cosine {c:.7} is below 0.9997");
    }
    println!("worst cosine {worst:.7}");
}
