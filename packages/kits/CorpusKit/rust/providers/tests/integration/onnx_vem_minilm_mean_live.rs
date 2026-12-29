use corpus_kit::encoder::{EncoderModelSpec, PlacementUnit, SpanInference};
use corpus_kit_providers::onnx_span_inference::OnnxSpanInference;
use corpus_kit_providers::onnx_tokenizer::OnnxTokenizer;
use corpus_kit_providers::pad_chunk_planes::pad_chunk_planes;
use corpus_kit_providers::{InferenceShape, VOCABULARY_FILE_NAME};

use crate::assert_norm_within_reference::assert_norm_within_reference;
use crate::cosine::cosine;
use crate::onnx_assets_root::onnx_assets_root;
use crate::vem_fixture::vem_fixture;

#[test]
fn vem_minilm_mean_graph_matches_lab_vectors() {
    let Some(root) = onnx_assets_root("onnx_vem_minilm_mean_live", "the MiniLM mean test") else { return; };
    let spec = EncoderModelSpec::floor();
    let model_dir = root.join(&spec.model_id);
    assert!(model_dir.is_dir(), "model directory {} must exist", model_dir.display());
    let fixture = vem_fixture();
    println!("fixture source: {} sha256 {}", fixture.source.record, fixture.source.asset_sha256);
    assert_eq!(fixture.texts.len(), 4);
    assert_eq!(fixture.planes_f16_bits.len(), 4);
    assert_eq!(fixture.mask_f16_bits.len(), 4);
    assert_eq!(fixture.pooled_f32_bits.len(), 4);
    let seam = OnnxSpanInference::load(&spec, &model_dir, PlacementUnit::NeuralEngine)
        .expect("the VEM MiniLM mean graph must load");
    let shapes: Vec<String> = seam.shapes().iter().map(InferenceShape::entrypoint_name).collect();
    assert_eq!(shapes, ["r1_l256"]);
    println!("placement: {:?}", seam.compute_placement());
    let tokenizer = OnnxTokenizer::from_vocabulary(&model_dir.join(VOCABULARY_FILE_NAME), spec.max_sequence)
        .expect("the MiniLM vocabulary must load");
    for (i, text) in fixture.texts.iter().enumerate() {
        let ids = tokenizer.encode(text).expect("text must tokenize");
        let (planes, mask) = pad_chunk_planes(&[&ids], seam.shapes()[0], tokenizer.pad_id())
            .expect("the ids must split into three planes");
        for (k, plane) in planes.iter().enumerate() {
            let bits: Vec<u16> = plane.iter().map(|v| v.to_bits()).collect();
            assert_eq!(bits, fixture.planes_f16_bits[i][k], "text {i} plane {k}");
        }
        let mask_bits: Vec<u16> = mask.iter().map(|v| v.to_bits()).collect();
        assert_eq!(mask_bits, fixture.mask_f16_bits[i], "text {i} mask");
    }
    println!("planes: all 4 texts match");
    let texts: Vec<&str> = fixture.texts.iter().map(String::as_str).collect();
    let vectors = seam.pooled_batch(&texts).expect("the VEM MiniLM mean graph must encode all texts");
    assert_eq!(vectors.len(), 4);
    let mut worst = f32::INFINITY;
    let mut maxd = 0.0_f32;
    let mut cosines = Vec::new();
    for (i, (actual, bits)) in vectors.iter().zip(&fixture.pooled_f32_bits).enumerate() {
        assert_eq!(actual.len(), 384, "text {i}");
        assert_eq!(bits.len(), 384, "reference text {i}");
        let reference: Vec<f32> = bits.iter().map(|&bits| f32::from_bits(bits)).collect();
        let c = cosine(actual, &reference);
        assert_norm_within_reference(&format!("text {i}"), actual, &reference);
        let d = actual.iter().zip(&reference).map(|(a, b)| (a - b).abs()).fold(0.0_f32, f32::max);
        println!("text {i}: cosine {c:.7} max_abs_diff {d:.6}");
        worst = worst.min(c);
        maxd = maxd.max(d);
        cosines.push(c);
    }
    println!("worst cosine {worst:.7} max abs difference {maxd:.6}");
    for (i, c) in cosines.iter().enumerate() {
        assert!(*c >= 0.9997, "text {i}: cosine {c:.7} is below 0.9997");
    }
}
