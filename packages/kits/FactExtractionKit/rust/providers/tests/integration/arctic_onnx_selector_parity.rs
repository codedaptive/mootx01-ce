use crate::env_path::env_path;
use fact_extraction_kit_providers::OnnxArcticSelector;
use serde_json::Value;

#[cfg(unix)]
fn peak_resident_bytes() -> Option<i64> {
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::zeroed();
    if unsafe { libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()) } != 0 { return None; }
    let max = unsafe { usage.assume_init() }.ru_maxrss as i64;
    Some(if cfg!(target_os = "macos") { max } else { max * 1024 })
}

#[test]
fn arctic_onnx_selector_matches_reference() {
    let Some(directory) = env_path("MOOT_ARCTIC_ONNX_SELECTOR") else {
        #[cfg(unix)]
        if let Some(bytes) = peak_resident_bytes() { println!("arctic-onnx-selector-peak baseline_resident_bytes={bytes}"); }
        println!("skip arctic-onnx-selector-parity: MOOT_ARCTIC_ONNX_SELECTOR is unset or empty");
        return;
    };
    let reference: Value = serde_json::from_slice(&std::fs::read(directory.join("reference.json")).unwrap()).unwrap();
    let manifest: Value = serde_json::from_slice(&std::fs::read(directory.join("selector_manifest.json")).unwrap()).unwrap();
    assert_eq!(reference["length"].as_u64(), Some(512));
    #[cfg(unix)]
    if let Some(bytes) = peak_resident_bytes() { println!("arctic-onnx-selector-peak before_load_resident_bytes={bytes}"); }
    let selector = OnnxArcticSelector::load(&directory, manifest["template_sha256"].as_str().unwrap()).unwrap();
    let heads = manifest["heads"].as_object().unwrap();
    let mut mismatches = Vec::new();
    let mut worst = 0.0_f64;
    for (_index, span) in reference["spans"].as_array().unwrap().iter().enumerate() {
        let name = format!("{}#{}", span["row_id"], span["span_index"]);
        let text = span["text"].as_str().unwrap();
        let ids = selector.input_ids(text).unwrap();
        let expected_ids: Vec<u32> = serde_json::from_value(span["input_ids"].clone()).unwrap();
        if ids != expected_ids { mismatches.push(format!("{name}: ids {ids:?}, expected {expected_ids:?}")); }
        let scores = selector.score_heads(text).unwrap();
        #[cfg(unix)]
        if _index == 0 {
            if let Some(bytes) = peak_resident_bytes() { println!("arctic-onnx-selector-peak after_load_first_score_resident_bytes={bytes}"); }
        }
        let expected_heads = span["probabilities"].as_object().unwrap();
        if scores.len() != heads.len() || expected_heads.len() != heads.len() {
            mismatches.push(format!("{name}: head counts differ"));
        }
        for (head, spec) in heads {
            let labels = spec["labels"].as_array().unwrap();
            let Some(expected) = expected_heads.get(head).and_then(Value::as_array) else {
                mismatches.push(format!("{name}: reference missing head {head}")); continue;
            };
            let Some(observed) = scores.get(head) else {
                mismatches.push(format!("{name}: output missing head {head}")); continue;
            };
            if expected.len() != labels.len() || observed.len() != labels.len() {
                mismatches.push(format!("{name}/{head}: label counts differ"));
            }
            for (label, value) in labels.iter().zip(expected) {
                let label = label.as_str().unwrap();
                let expected = value.as_f64().unwrap();
                let Some(actual) = observed.get(label) else {
                    mismatches.push(format!("{name}/{head}: missing label {label}")); continue;
                };
                let diff = (actual - expected).abs();
                if diff.is_finite() { worst = worst.max(diff); }
                if !diff.is_finite() || diff > 0.01 {
                    mismatches.push(format!("{name}/{head}/{label}: got {actual}, expected {expected}, diff {diff}"));
                }
            }
        }
    }
    println!("arctic-onnx-selector-parity worst_abs_diff={worst}");
    assert!(mismatches.is_empty(), "{mismatches:#?}");
}
