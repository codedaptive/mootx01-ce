//! The finder-loop tests that read the committed vectors and parameters in
//! `Tests/Conformance` (`finder_loop_vectors_smallest3.json`, pinned by its
//! SHA-256, and `finder_loop_params_r5.json`): the replay of the three recorded
//! cases through `run`, and the parameters and rules against the vectors. They
//! read real files, so they are integration tests (rule 11). Swift:
//! `Tests/Integration/FactExtractionKitIntegrationTests/FactFinderLoopVectorIntegrationTests.swift`.
//! The helpers are copies of the unit file's (`tests/finder_loop_conformance.rs`):
//! the two test programs share no source.
use fact_extraction_kit::FactExtractionError;
use fact_extraction_kit_providers::fact_finder_loop::{FactFinderLoopParameters, run, EPS, JOINER};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::Path;

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Tests/Conformance").join(name)).unwrap()
}

#[test]
fn parameters_and_rules_match_vectors() {
    let bytes = fixture("finder_loop_vectors_smallest3.json");
    assert_eq!(format!("{:x}", Sha256::digest(&bytes)),
        "006a2bff31daeed4c4124df89383371cda92270c86b65d3209e4f9113059ec8a");
    let vector: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(FactFinderLoopParameters::from_json(&fixture("finder_loop_params_r5.json")).unwrap(),
        FactFinderLoopParameters::from_json(&serde_json::to_vec(&vector["params"]).unwrap()).unwrap());
    assert_eq!(EPS, vector["rules"]["eps"].as_f64().unwrap());
    assert_eq!(JOINER, vector["rules"]["joiner"].as_str().unwrap());
    assert_eq!(vector["cases"].as_array().unwrap().len(), 3);
}

pub(crate) fn replay_case(case: &Value, parameters: &FactFinderLoopParameters) {
    let input = &case["inputs"];
    let memory = input["memory_id"].as_str().unwrap();
    let scores = input["scores"].as_array().unwrap();
    let finder = input["finder_tokens"].as_array().unwrap();
    let tokens = input["input_tokens"].as_array().unwrap();
    let left_out = input["left_out"].as_object().unwrap().keys().cloned().collect();
    let result = run(input["text"].as_str().unwrap(), parameters, &left_out,
        |windows| windows.iter().map(|w| {
            let entry = scores.iter().find(|s| s["lo"] == json!(w.lo) && s["hi"] == json!(w.hi))
                .ok_or_else(|| FactExtractionError::InvalidRequest(format!("{memory}: missing score span ({}, {})", w.lo, w.hi)))?;
            Ok(serde_json::from_value(entry["p"].clone()).unwrap())
        }).collect(),
        |text| finder.iter().find(|v| v["text"] == text).and_then(|v| v["tokens"].as_u64())
            .and_then(|n| usize::try_from(n).ok()).ok_or_else(|| FactExtractionError::InvalidRequest(format!("{memory}: missing finder text {text:?}"))),
        |kind, text| tokens.iter().find(|v| v["kind"] == kind && v["text"] == text).and_then(|v| v["tokens"].as_u64())
            .and_then(|n| usize::try_from(n).ok()).ok_or_else(|| FactExtractionError::InvalidRequest(format!("{memory}: missing input ({kind:?}, {text:?})")))
    ).unwrap();
    let actual = json!({
        "words": result.words.iter().map(|w| json!([w.start,w.end])).collect::<Vec<_>>(),
        "first_wave": result.first_wave.iter().map(|w| json!([w.lo,w.hi])).collect::<Vec<_>>(),
        "peaks": result.peaks.iter().map(|p| json!({"kind":p.kind,"window":p.window,"score":p.score})).collect::<Vec<_>>(),
        "shrink": result.shrink.iter().map(|s| json!({"kind":s.kind,"window":s.window,
            "asks":s.asks.iter().map(|a| json!({"lo":a.lo,"hi":a.hi,"score":a.score})).collect::<Vec<_>>(),
            "result":{"lo":s.result.lo,"hi":s.result.hi,"score":s.result.score}})).collect::<Vec<_>>(),
        "blocks": result.blocks.iter().map(|b| json!({"kind":b.kind,"start":b.start,"end":b.end,"lo":b.lo,"hi":b.hi,"targets":b.targets})).collect::<Vec<_>>(),
        "left_out": result.left_out,
        "payloads": result.payloads.iter().map(|p| json!({"kind":p.kind,"pieces":p.pieces.iter().map(|w| json!([w.lo,w.hi])).collect::<Vec<_>>(),
            "text":p.text,"input_tokens":p.input_tokens,"targets":p.targets,"oversize":p.oversize(),"over_targets":p.over_targets()})).collect::<Vec<_>>()
    });
    assert_eq!(actual, case["expected"], "{memory}");
}

#[test]
fn pinned_vectors_replay() {
    let bytes = fixture("finder_loop_vectors_smallest3.json");
    assert_eq!(format!("{:x}", Sha256::digest(&bytes)), "006a2bff31daeed4c4124df89383371cda92270c86b65d3209e4f9113059ec8a");
    let vector: Value = serde_json::from_slice(&bytes).unwrap();
    let p = FactFinderLoopParameters::from_json(&serde_json::to_vec(&vector["params"]).unwrap()).unwrap();
    let cases = vector["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 3);
    for case in cases { replay_case(case, &p); }
}
