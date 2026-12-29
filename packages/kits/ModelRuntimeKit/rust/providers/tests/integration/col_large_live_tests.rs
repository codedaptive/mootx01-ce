// codechi:test rit
use super::*;
use crate::col_support::{figure, peak_bytes, scores, streamed_asset, CPU_BUILD_FIGURE, KEPT_GATED_TEXTS, NPU_FIGURE_OF_RECORD, PRECISION_FP16, TEXTS};

#[test]
#[ignore = "requires ONNX Runtime and the COL large fp16 ONNX package"]
fn col_large_fp16_scores_the_record_texts() {
    let model = std::fs::canonicalize(std::env::var_os("MOOT_COL_LARGE_ONNX_ASSET").expect("MOOT_COL_LARGE_ONNX_ASSET"))
        .expect("model path");
    let mut files: Vec<PathBuf> = std::fs::read_dir(model.parent().expect("model directory")).expect("list directory")
        .map(|entry| entry.expect("entry").path()).filter(|path| path.is_file()).collect();
    files.sort();
    let assets: Vec<_> = files.iter().map(|path| streamed_asset(path)).collect();
    let installed: i64 = assets.iter().map(|a| a.bytes).sum();
    let mut descriptor = ModelPackageDescriptor { package_id: String::new(), checkpoint_revision: "col-large-onnx-fp16-digits-npu".into(),
        tokenizer_hash: String::new(), architecture: "llmlingua2-xlmr-onnx".into(), precision: PRECISION_FP16.into(),
        backend_abi: "onnx-llmlingua2-token-scores-v2".into(), adapter_version: "1".into(),
        supported_task_kinds: ["token-scoring".into(), "structured-generation".into()].into_iter().collect(),
        languages: ["multilingual".into()].into_iter().collect(), input_limit: 512, output_limit: 512,
        installed_bytes: installed, estimated_peak_bytes: installed, assets };
    descriptor.package_id = descriptor.derived_package_id().expect("package id");
    let (mut backend, placement) = LLMLinguaOnnxBackendFactory::default().load_placed(&descriptor).expect("load");
    let provider = match placement.unit {
        "neural-engine" => "CoreMLExecutionProvider CPUAndNeuralEngine",
        "gpu" => "CoreMLExecutionProvider CPUAndGPU",
        _ => "CPUExecutionProvider",
    };
    let scored: Vec<Vec<f64>> = TEXTS.iter().map(|(ids, _)| scores(backend.as_mut(), ids)).collect();
    let hold = model_runtime_kit::receipt_hold::duration(std::env::var("MOOT_RECEIPT_HOLD_SECONDS").ok().as_deref());
    if let Some(hold) = hold {
        let started = Instant::now();
        while started.elapsed() < hold {
            for (ids, _) in TEXTS { scores(backend.as_mut(), ids); }
        }
    }
    let record = |logits: &[f32]| -> Vec<f64> { logits.iter().map(|&l| half::f16::from_f32(l).to_f64()).collect() };
    let mut worst = 0.0f64;
    let (mut decisions, mut decisions_same) = (Vec::new(), Vec::new());
    for ((_, logits), text_scores) in TEXTS.iter().zip(&scored) {
        let expected = record(logits);
        decisions.push(text_scores.iter().enumerate().filter(|(_, &s)| s > 0.5).map(|(i, _)| i).collect::<Vec<_>>());
        decisions_same.push(expected.iter().zip(text_scores).filter(|(&r, &s)| (r > 0.0) == (s > 0.5)).count());
        worst = expected.iter().zip(text_scores).map(|(&r, &s)| ((s / (1.0 - s)).ln() - r).abs()).fold(worst, f64::max);
    }
    println!("COL_LARGE_LIVE {}", serde_json::json!({"port": "rust", "placement": placement.to_string(),
        "provider": provider, "peak_bytes": peak_bytes(), "hold_seconds": hold.map_or(0.0, |d| d.as_secs_f64()), "decisions": decisions,
        "agreement": {"against": "onnx-forms/COL-large-onnx-fp16-digits-npu engine_outputs.npz", "worst": worst,
            "decisions_same": decisions_same, "tokens": TEXTS.map(|(ids, _)| ids.len())},
        "cpu_build_figure": figure(CPU_BUILD_FIGURE), "npu_figure_of_record": figure(NPU_FIGURE_OF_RECORD)}));
    for (text, (((ids, logits), text_scores), actual)) in TEXTS.iter().zip(&scored).zip(&decisions).enumerate() {
        assert_eq!(text_scores.len(), ids.len(), "text {text}: one score per id");
        assert!(text_scores.iter().all(|s| s.is_finite() && (0.0..=1.0).contains(s)), "text {text}: scores in [0, 1]");
        let kept: Vec<usize> = record(logits).iter().enumerate().filter(|(_, &r)| r > 0.0).map(|(i, _)| i).collect();
        if text < KEPT_GATED_TEXTS { assert_eq!(*actual, kept, "text {text}: kept positions"); }
    }
    backend.unload();
}
