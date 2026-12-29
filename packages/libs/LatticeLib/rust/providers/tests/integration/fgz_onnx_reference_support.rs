use model_runtime_kit::{ModelComputeUnit, ModelPlacements};
use serde::Deserialize;
use std::path::{Path, PathBuf};

pub const LABELS_PER_CALL: usize = 14;

#[derive(Deserialize)]
pub struct Cases<T> {
    pub cases: Vec<T>,
}

#[derive(Deserialize)]
pub struct Reference {
    pub calls: Vec<ReferenceCall>,
}

#[derive(Deserialize)]
pub struct ReferenceCall {
    pub case: String,
    pub group: usize,
    pub window: usize,
    pub ids: Vec<u32>,
    pub logits: Vec<f32>,
}

#[derive(Deserialize)]
pub struct PromptInput {
    pub name: String,
    pub labels: Vec<String>,
    pub text: String,
}

#[derive(Deserialize)]
pub struct PromptCase {
    pub name: String,
    pub ids: Vec<u32>,
}

pub fn asset() -> Option<PathBuf> {
    if std::env::var_os("ORT_DYLIB_PATH").is_none_or(|value| value.is_empty()) {
        println!("skipped: ORT_DYLIB_PATH unset; set it to the ONNX Runtime library");
        return None;
    }
    let path = PathBuf::from(std::env::var_os("MOOT_LATTICE_FGZ_ONNX_ASSET").unwrap_or_else(|| {
        "/Users/claude/devlop/ai-model-lab-runs/onnx-forms/FGZ-instruct-edge-onnx-fp16-digits-c14-l1024-omega-0b4efe01-r5/FGZ-instruct-edge-onnx-fp16-digits-c14-l1024-omega-0b4efe01-r5/FGZ-instruct-edge-onnx-fp16-digits-c14-l1024-omega-0b4efe01-r5-r1_l1024.onnx".into()
    }));
    if !path.is_file() {
        println!("skipped: FGZ ONNX asset absent; set MOOT_LATTICE_FGZ_ONNX_ASSET");
        return None;
    }
    Some(path)
}

pub fn conformance() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Tests/Conformance")
}

pub fn reference() -> Reference {
    let path = conformance().join("gliclass_fgz_onnx_reference_v1.json");
    assert!(path.is_file(), "gliclass_fgz_onnx_reference_v1.json absent while ORT and the FGZ ONNX asset are present: the live run fails without the lab's reference");
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

pub fn assert_ladder_placement(placements: &ModelPlacements) -> ModelComputeUnit {
    let all = placements.all();
    assert_eq!(all.len(), 1, "one load placed: {all:?}");
    assert_eq!(all[0].model, "gliclass classifier");
    assert_eq!(all[0].requested_unit, ModelComputeUnit::NeuralEngine);
    all[0].unit
}

pub fn compare(call: &str, actual: &[f32], expected: &[f32], gap: &mut f32, flips: &mut Vec<String>) {
    let Some(expected) = expected.get(..actual.len()) else {
        panic!("{call}: reference row has {} logits, narrower than the product's {}", expected.len(), actual.len());
    };
    for (index, (value, target)) in actual.iter().zip(expected).enumerate() {
        assert!(value.is_finite(), "{call} label {index}: logit not finite");
        *gap = gap.max((value - target).abs());
        if (*value > 0.0) != (*target > 0.0) {
            flips.push(format!("{call} label {index}: product {value}, reference {target}"));
        }
    }
}

pub fn assert_no_flips(flips: &[String]) {
    assert!(flips.is_empty(), "decisions differ from the lab's ONNX reference (LATTICELIB_SPEC § 11): {flips:#?}");
}
