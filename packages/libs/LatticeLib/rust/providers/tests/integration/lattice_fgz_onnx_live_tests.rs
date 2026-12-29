use crate::fgz_onnx_reference_support::{
    asset, assert_ladder_placement, assert_no_flips, compare, conformance, reference, Cases, PromptCase, PromptInput,
    LABELS_PER_CALL,
};
use lattice_lib_providers::{classification_windows, label_window, load_onnx_lattice_scorer, load_prompt_tokenizer, prompt_ids};
use model_runtime_kit::ModelPlacements;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

#[test]
fn fgz_onnx_matches_reference() {
    let Some(asset) = asset() else { return };
    let reference = reference();
    let prompts: Cases<PromptInput> = serde_json::from_slice(
        &std::fs::read(conformance().join("gliclass_prompt_ids_v1.json")).unwrap(),
    ).unwrap();
    let tokenizer = load_prompt_tokenizer(&conformance().join("gliclass_tokenizer_v1.json")).unwrap();
    let mut calls = Vec::new();
    for case in &prompts.cases {
        for (group_index, group) in case.labels.chunks(LABELS_PER_CALL).enumerate() {
            let (ids, special) = prompt_ids(&tokenizer, group, &case.text).unwrap();
            for (window_index, ids) in classification_windows(&ids, &special, 1024).unwrap().into_iter().enumerate() {
                calls.push((&case.name, group_index, window_index, group.len(), ids));
            }
        }
    }
    assert_eq!(calls.len(), reference.calls.len(), "graph call count differs: the caller splits the 39-label cases into groups of 14 (14/14/11), since the product refuses more than 14 labels (LATTICELIB_SPEC § 11)");
    let placements = ModelPlacements::default();
    let mut scorer = load_onnx_lattice_scorer(&asset, &placements).unwrap();
    let unit = assert_ladder_placement(&placements);
    let mut gap = 0.0_f32;
    let mut flips = Vec::new();
    let mut windows = Vec::new();
    for ((name, group, window, labels, ids), expected) in calls.into_iter().zip(&reference.calls) {
        let call = format!("{name} group {group} window {window}");
        assert_eq!((name.as_str(), group, window), (expected.case.as_str(), expected.group, expected.window),
            "{call}: call identity differs");
        assert_eq!(ids, expected.ids, "{call}: ids differ");
        let window_ids = label_window(ids, labels, 50_368, 50_369).unwrap();
        let actual = scorer.logits(&window_ids, &AtomicBool::new(false)).unwrap();
        assert_eq!(actual.len(), labels, "{call}: logit count");
        compare(&call, &actual, &expected.logits, &mut gap, &mut flips);
        windows.push(window_ids);
    }
    println!("FGZ ONNX live {}: calls {}, max_abs_diff {gap}, decision flips {}", unit.as_str(), reference.calls.len(), flips.len());
    assert_no_flips(&flips);
    let hold = model_runtime_kit::receipt_hold::duration(std::env::var("MOOT_RECEIPT_HOLD_SECONDS").ok().as_deref());
    if let Some(hold) = hold {
        let started = Instant::now();
        while started.elapsed() < hold {
            for window in &windows { scorer.logits(window, &AtomicBool::new(false)).unwrap(); }
        }
    }
}

#[test]
fn fgz_onnx_loads_on_its_ladder_and_scores() {
    let Some(asset) = asset() else { return };
    let reference = reference();
    let expected = reference.calls.iter().find(|call| call.case == "plain_2").unwrap();
    let prompts: Cases<PromptCase> = serde_json::from_slice(
        &std::fs::read(conformance().join("gliclass_prompt_ids_v1.json")).unwrap(),
    ).unwrap();
    let prompt = prompts.cases.into_iter().find(|case| case.name == "plain_2").unwrap();
    assert_eq!(prompt.ids, expected.ids, "plain_2: ids differ");
    let placements = ModelPlacements::default();
    let mut scorer = load_onnx_lattice_scorer(&asset, &placements).unwrap();
    let unit = assert_ladder_placement(&placements);
    let window = label_window(prompt.ids, 2, 50_368, 50_369).unwrap();
    let logits = scorer.logits(&window, &AtomicBool::new(false)).unwrap();
    assert_eq!(logits.len(), 2);
    let mut gap = 0.0_f32;
    let mut flips = Vec::new();
    compare("plain_2 group 0 window 0", &logits, &expected.logits, &mut gap, &mut flips);
    println!("FGZ ONNX load {}: plain_2 max_abs_diff {gap}", unit.as_str());
    assert_no_flips(&flips);
}
