// codechi:test rit
//! The COL small fp16 ONNX package scored live, for the model lab's receipt
//! tool. The three texts are the lab record
//! `onnx-forms/COL-small-onnx-fp16-digits.json`'s; their ids come from its
//! `inputs.npz` and their kept positions (keep probability > 0.5,
//! keep_logit > 0) from its `engine_outputs.npz`.
//!
//! `MOOT_RECEIPT_HOLD_SECONDS`, when set, keeps scoring windows that many
//! seconds after the checks, while the lab samples this process's peak.
use super::*;
use crate::col_support::{col_small_descriptor, scores, COL_SMALL_TEXTS};

#[test]
#[ignore = "requires ONNX Runtime and the COL small fp16 ONNX package"]
fn col_small_fp16_scores_the_record_texts() {
    let model = std::fs::canonicalize(std::env::var_os("MOOT_COL_SMALL_ONNX_ASSET").expect("MOOT_COL_SMALL_ONNX_ASSET"))
        .expect("model path");
    let descriptor = col_small_descriptor(&model);
    let (mut backend, placement) = LLMLinguaOnnxBackendFactory::default().load_placed(&descriptor).expect("load");
    for (text, (ids, kept)) in COL_SMALL_TEXTS.iter().enumerate() {
        let scores = scores(backend.as_mut(), ids);
        println!("COL_SMALL_LIVE {}", serde_json::json!({"placement": placement.to_string(), "port": "rust",
            "scores": scores, "text": text}));
        assert_eq!(scores.len(), ids.len(), "text {text}: one score per id");
        assert!(scores.iter().all(|s| s.is_finite() && (0.0..=1.0).contains(s)), "text {text}: scores in [0, 1]");
        let actual: Vec<usize> = scores.iter().enumerate().filter(|(_, &s)| s > 0.5).map(|(i, _)| i).collect();
        assert_eq!(actual, *kept, "text {text}: kept positions");
    }
    let hold = model_runtime_kit::receipt_hold::duration(std::env::var("MOOT_RECEIPT_HOLD_SECONDS").ok().as_deref());
    if let Some(hold) = hold {
        let started = Instant::now();
        while started.elapsed() < hold {
            for (ids, _) in COL_SMALL_TEXTS { scores(backend.as_mut(), ids); }
        }
    }
    backend.unload();
}
