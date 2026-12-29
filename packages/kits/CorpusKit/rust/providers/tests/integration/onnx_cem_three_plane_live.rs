#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use corpus_kit::encoder::{CrossEncoderProfile, PairInference, PlacementUnit};
use corpus_kit_providers::hosting;
use corpus_kit_providers::onnx_pair_inference::OnnxPairInference;
use corpus_kit_providers::InferenceShape;
use model_runtime_kit::compile_ahead::{CompileOutcome, ModelUnitCompile};
use model_runtime_kit::{ModelComputeUnit, ModelHostLoaders};
use serde::Deserialize;

use crate::source::Source;

#[derive(Deserialize)]
struct Fixture {
    source: Source,
    pairs: Vec<[String; 2]>,
    ids: Vec<Vec<u32>>,
    type_ids: Vec<Vec<u32>>,
    logit_f16_bits: Vec<u16>,
    labels: Vec<u8>,
    worst: f32,
}

#[cfg(unix)]
fn run_cem_three_plane(unit: PlacementUnit) {
    let model_id = "CEM-ms-marco-minilm-l6-onnx-fp16-hilo-even";
    let graph_root = PathBuf::from(
        std::env::var_os("MOOT_CEM_ONNX_DIR")
            .expect("MOOT_CEM_ONNX_DIR must name the folder holding CEM-ms-marco-minilm-l6-onnx-fp16-hilo-even"),
    );
    let vocab = PathBuf::from(
        std::env::var_os("MOOT_CEM_VOCAB").expect("MOOT_CEM_VOCAB must name the ms-marco vocab.txt file"),
    );
    std::env::var_os("ORT_DYLIB_PATH").expect("ORT_DYLIB_PATH must name the ONNX Runtime library");
    let model_dir = std::env::temp_dir().join(format!("cem-three-plane-{}-{unit:?}-{model_id}", std::process::id()));
    let _ = std::fs::remove_dir_all(&model_dir);
    std::fs::create_dir_all(&model_dir).expect("the scratch model folder must be created");
    symlink(graph_root.join(model_id), model_dir.join(model_id)).expect("the graph link must be created");
    symlink(&vocab, model_dir.join("vocab.txt")).expect("the vocab link must be created");
    let fixture: Fixture = serde_json::from_str(include_str!("../fixtures/cem_ms_marco_three_plane.json"))
        .expect("the extracted CEM reference fixture must be valid JSON");
    println!("fixture source: {} sha256 {}", fixture.source.record, fixture.source.asset_sha256);
    assert_eq!(fixture.pairs.len(), 4);
    assert_eq!(fixture.ids.len(), 4);
    assert_eq!(fixture.type_ids.len(), 4);
    assert_eq!(fixture.logit_f16_bits.len(), 4);
    assert_eq!(fixture.labels.len(), 4);
    let profile = CrossEncoderProfile {
        model_id: model_id.to_string(),
        max_sequence: 512,
        ..CrossEncoderProfile::minilm_l6()
    };
    if unit == PlacementUnit::NeuralEngine {
        let mut loaders = ModelHostLoaders::default();
        loaders.pair_scorers.insert(model_id.into(), hosting::pair_scorer_loader_for(profile.clone(), model_dir.clone()));
        let outcomes = model_runtime_kit::compile_ahead::compile_model(
            model_id, &loaders, &[ModelComputeUnit::NeuralEngine], |_, _| {},
        );
        println!("compile outcomes: {outcomes:?}");
        assert!(
            matches!(
                outcomes.as_slice(),
                [ModelUnitCompile { unit: ModelComputeUnit::NeuralEngine,
                    outcome: CompileOutcome::Compiled | CompileOutcome::AlreadyCompiled, .. }]
            ),
            "the Neural Engine compile must succeed, saw {outcomes:?}"
        );
    }
    let seam = OnnxPairInference::load(&profile, &model_dir, unit)
        .expect("the CEM three-plane graph must load");
    if unit == PlacementUnit::NeuralEngine {
        let placement = seam.compute_placement().expect("the loaded graph must report its placement");
        println!("loaded_on: unit {:?} provider {}", placement.unit, placement.provider);
        println!("fallback reason: {:?}", placement.fallback_reason);
        assert_eq!(placement.unit, PlacementUnit::NeuralEngine,
            "the graph must load on the Neural Engine, saw {:?} on {}", placement.unit, placement.provider);
        assert_eq!(placement.fallback_reason, None,
            "the Neural Engine load must not fall back, saw {:?}", placement.fallback_reason);
    }
    let shapes: Vec<String> = seam.shapes().iter().map(InferenceShape::entrypoint_name).collect();
    assert_eq!(shapes, ["r1_l512"]);
    for (i, pair) in fixture.pairs.iter().enumerate() {
        let tokens = seam.encode_pair(&pair[0], &pair[1]).expect("pair must tokenize");
        assert_eq!(tokens.ids, fixture.ids[i], "pair {i} ids");
        assert_eq!(tokens.type_ids, fixture.type_ids[i], "pair {i} type ids");
    }
    let mut logits = Vec::new();
    for (i, pair) in fixture.pairs.iter().enumerate() {
        let result = seam.logits(&pair[0], &[&pair[1]]).expect("the CEM graph must score the pair");
        assert_eq!(result.len(), 1, "pair {i}");
        logits.push(result[0]);
    }
    for (i, &logit) in logits.iter().enumerate() {
        assert_eq!(u8::from(logit > 0.0), fixture.labels[i], "pair {i} label");
    }
    let mut checks = Vec::new();
    for (i, &logit) in logits.iter().enumerate() {
        let bits = fixture.logit_f16_bits[i];
        let reference = half::f16::from_bits(bits).to_f32();
        let step = (half::f16::from_bits(bits + 1).to_f32() - reference).abs();
        let diff = (logit - reference).abs();
        println!("pair {i}: logit {logit} reference {reference} diff {diff} fp16 step {step} bound {}", fixture.worst + step);
        checks.push((diff, fixture.worst + step));
    }
    let (worst_diff, worst_bound) = checks.iter().copied().fold((0.0_f32, 0.0_f32), |w, c| if c.0 > w.0 { c } else { w });
    println!("worst diff {worst_diff} bound {worst_bound}");
    if unit == PlacementUnit::Cpu {
        for (i, (diff, bound)) in checks.iter().enumerate() {
            assert!(diff <= bound, "pair {i}: diff {diff} exceeds {bound}");
        }
    }
}

#[cfg(unix)]
#[test]
#[ignore = "requires MOOT_CEM_ONNX_DIR, MOOT_CEM_VOCAB and ORT_DYLIB_PATH"]
fn cem_three_plane_graph_matches_lab_vectors() {
    run_cem_three_plane(PlacementUnit::Cpu);
}

#[cfg(unix)]
#[test]
#[ignore = "requires MOOT_CEM_ONNX_DIR, MOOT_CEM_VOCAB and ORT_DYLIB_PATH"]
fn cem_three_plane_graph_on_the_neural_engine_reports_its_gap() {
    run_cem_three_plane(PlacementUnit::NeuralEngine);
}
