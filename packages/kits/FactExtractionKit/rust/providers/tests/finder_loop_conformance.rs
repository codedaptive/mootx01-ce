// codechi:test rit
//! Contract cases shared with the Swift finder-loop conformance tests.
use fact_extraction_kit::FactExtractionError;
use fact_extraction_kit_providers::fact_finder_loop::{
    FactFinderLoopBlock, FactFinderLoopParameters, FactFinderLoopPeak, FactFinderLoopWindow,
    FactFinderLoopWord, first_wave, pack, peaks, run, shrink, words,
};
use serde_json::{json, Value};
use std::collections::BTreeMap;

const BASE: &str = r#"{"reference_commit":"fixture-commit","window_tokens":6,"step_words":2,"peak_mode":"height","peak_height":0.5,"peak_prominence":0.1,"peak_z":2.0,"shrink_sides":"both","trim_words":1,"drop_rule":"step","drop":0.5,"payload_budget":14,"max_targets":2}"#;

fn refusal(bytes: &[u8], expected: &str) {
    match FactFinderLoopParameters::from_json(bytes) {
        Err(FactExtractionError::InvalidRequest(message)) => assert_eq!(message, expected),
        other => panic!("expected invalid request, got {other:?}"),
    }
}

#[test]
fn parameter_refusals() {
    let cases = [
        ("[]".to_string(), "not a well-formed JSON object"),
        (r#"{"drop":1,"drop":2}"#.to_string(), "not a well-formed JSON object"),
        (BASE.replace(r#""drop":0.5"#, r#""drop":0.5,"z":1,"a":1"#), "unknown blanks: a, z"),
        (BASE.replace(r#""drop":0.5,"#, ""), "unfilled blanks: drop (Q-625-SETTING)"),
        (BASE.replace(r#""drop":0.5"#, r#""drop":null"#), "unfilled blanks: drop (Q-625-SETTING)"),
        (BASE.replace(r#""drop":0.5"#, r#""drop":null,"z":1"#), "unknown blanks: z; unfilled blanks: drop (Q-625-SETTING)"),
        (BASE.replace(r#""window_tokens":6"#, r#""window_tokens":10.0"#), "window_tokens must be an int at least 1"),
        (BASE.replace(r#""window_tokens":6"#, r#""window_tokens":true"#), "window_tokens must be an int at least 1"),
        (BASE.replace(r#""window_tokens":6"#, r#""window_tokens":0"#), "window_tokens must be an int at least 1"),
        (BASE.replace(r#""drop":0.5"#, r#""drop":true"#), "drop must be a number"),
        (BASE.replace(r#""drop":0.5"#, r#""drop":-1"#), "drop must not be negative or NaN"),
        (BASE.replace("fixture-commit", ""), "reference_commit must be a non-empty string"),
        (BASE.replace("fixture-commit", r" \t"), "reference_commit must be a non-empty string"),
        (BASE.replace(r#""peak_mode":"height""#, r#""peak_mode":"bad""#), "peak_mode must be one of height, zscore"),
        (BASE.replace(r#""shrink_sides":"both""#, r#""shrink_sides":"bad""#), "shrink_sides must be one of left, right, both"),
        (BASE.replace(r#""drop_rule":"step""#, r#""drop_rule":"bad""#), "drop_rule must be one of step, peak"),
    ];
    for (bytes, reason) in cases {
        refusal(bytes.as_bytes(), &format!("invalid finder loop parameters: {reason}"));
    }
}

#[test]
fn all_integer_and_number_blanks_are_validated_in_order() {
    for (name, original) in [("window_tokens", "6"), ("step_words", "2"), ("trim_words", "1"),
        ("payload_budget", "14"), ("max_targets", "2")] {
        for bad in ["0", "10.0", "1e1", "true"] {
            let text = BASE.replace(&format!("\"{name}\":{original}"), &format!("\"{name}\":{bad}"));
            refusal(text.as_bytes(), &format!("invalid finder loop parameters: {name} must be an int at least 1"));
        }
    }
    for (name, original) in [("drop", "0.5"), ("peak_height", "0.5"), ("peak_prominence", "0.1"), ("peak_z", "2.0")] {
        let text = BASE.replace(&format!("\"{name}\":{original}"), &format!("\"{name}\":true"));
        refusal(text.as_bytes(), &format!("invalid finder loop parameters: {name} must be a number"));
    }
    let text = BASE.replace(r#""window_tokens":6"#, r#""window_tokens":0"#)
        .replace(r#""step_words":2"#, r#""step_words":0"#);
    refusal(text.as_bytes(), "invalid finder loop parameters: window_tokens must be an int at least 1");
}

fn hand_params(edits: &[(&str, Value)]) -> FactFinderLoopParameters {
    let mut p = json!({"reference_commit":"fixture-commit", "window_tokens":6, "step_words":2,
        "peak_mode":"height", "peak_height":0.5, "peak_prominence":0.1, "peak_z":2.0,
        "shrink_sides":"both", "trim_words":1, "drop_rule":"step", "drop":0.5,
        "payload_budget":14, "max_targets":2});
    for (key, value) in edits { p[*key] = value.clone(); }
    FactFinderLoopParameters::from_json(&serde_json::to_vec(&p).unwrap()).unwrap()
}

fn score(value: f64) -> BTreeMap<String, f64> { BTreeMap::from([("a".into(), value)]) }

#[test]
fn single_over_width_word_stays_in_wave() {
    let text = "elephant cat";
    let wave = first_wave(text, &words(text), 2, 1, |text| Ok(if text == "elephant" { 8 } else { 1 })).unwrap();
    assert_eq!(wave.iter().map(|w| (w.lo, w.hi)).collect::<Vec<_>>(), [(0, 1), (1, 2)]);
}

#[test]
fn end_and_plateau_peaks() {
    let result = peaks(&[score(0.8), score(0.2), score(0.9), score(0.9), score(0.1)], &hand_params(&[]));
    assert_eq!(result.iter().map(|p| (p.window, p.score)).collect::<Vec<_>>(), [(0, 0.8), (2, 0.9)]);
}

#[test]
fn flat_prominence_is_zero() {
    let scores = [score(0.8), score(0.8)];
    assert!(peaks(&scores, &hand_params(&[])).is_empty());
    assert_eq!(peaks(&scores, &hand_params(&[("peak_prominence", json!(0))])).iter().map(|p| p.window).collect::<Vec<_>>(), [0]);
}

#[test]
fn zscore_uses_population_deviation() {
    let p = hand_params(&[("peak_mode", json!("zscore")), ("peak_z", json!(1.3))]);
    assert_eq!(peaks(&[score(0.0), score(0.0), score(1.0)], &p).iter().map(|p| p.window).collect::<Vec<_>>(), [2]);
    assert!(peaks(&[score(1.0), score(1.0)], &p).is_empty());
}

#[test]
fn shrink_step_and_peak_use_different_baselines() {
    let windows = [FactFinderLoopWindow { lo: 0, hi: 4 }];
    let inputs = [FactFinderLoopPeak { kind: "a".into(), window: 0, score: 1.0 }];
    let step = shrink(&inputs, &windows, &hand_params(&[("shrink_sides", json!("left")), ("drop", json!(0.3))]),
        |asks| Ok(asks.iter().map(|w| score(if w.lo == 1 { 0.8 } else { 0.6 })).collect())).unwrap();
    let peak = shrink(&inputs, &windows, &hand_params(&[("shrink_sides", json!("left")), ("drop_rule", json!("peak")), ("drop", json!(0.3))]),
        |asks| Ok(asks.iter().map(|w| score(if w.lo == 1 { 0.8 } else { 0.6 })).collect())).unwrap();
    assert_eq!((step[0].result.lo, step[0].result.hi, step[0].result.score), (3, 4, 0.6));
    assert_eq!((peak[0].result.lo, peak[0].result.hi, peak[0].result.score), (1, 4, 0.8));
    assert_eq!(peak[0].asks.iter().map(|a| (a.lo,a.hi)).collect::<Vec<_>>(), [(1,4),(2,4)]);
}

#[test]
fn shrink_batches_peaks_in_order_and_tries_both_sides() {
    let inputs = [FactFinderLoopPeak { kind: "a".into(), window: 0, score: 1.0 },
        FactFinderLoopPeak { kind: "b".into(), window: 1, score: 1.0 }];
    let windows = [FactFinderLoopWindow { lo: 0, hi: 3 }, FactFinderLoopWindow { lo: 2, hi: 5 }];
    let mut rounds = Vec::new();
    let result = shrink(&inputs, &windows, &hand_params(&[]), |asks| {
        rounds.push(asks.iter().map(|w| (w.lo, w.hi)).collect::<Vec<_>>());
        Ok(asks.iter().map(|_| BTreeMap::from([("a".to_string(), 0.1), ("b".to_string(), 0.1)])).collect())
    }).unwrap();
    assert_eq!(rounds, [vec![(1, 3), (3, 5)], vec![(0, 2), (2, 4)]]);
    assert_eq!(result.iter().map(|r| r.kind.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    assert_eq!(result.iter().map(|r| (r.result.lo, r.result.hi)).collect::<Vec<_>>(), [(0, 3), (2, 5)]);
}

#[test]
fn shrink_right_trims_only_right() {
    let result = shrink(&[FactFinderLoopPeak { kind: "a".into(), window: 0, score: 1.0 }],
        &[FactFinderLoopWindow { lo: 0, hi: 3 }], &hand_params(&[("shrink_sides", json!("right"))]),
        |asks| Ok(asks.iter().map(|w| score(if w.hi == 2 { 0.8 } else { 0.1 })).collect())).unwrap();
    assert_eq!(result[0].asks.iter().map(|a| (a.lo,a.hi)).collect::<Vec<_>>(), [(0,2),(0,1)]);
    assert_eq!((result[0].result.lo,result[0].result.hi,result[0].result.score), (0,2,0.8));
}

#[test]
fn score_count_mismatch_is_refused() {
    let result = shrink(&[FactFinderLoopPeak { kind: "a".into(), window: 0, score: 1.0 }],
        &[FactFinderLoopWindow { lo: 0, hi: 2 }], &hand_params(&[]), |_| Ok(vec![]));
    match result {
        Err(FactExtractionError::InvalidRequest(message)) => assert_eq!(message, "finder loop scores differ from the windows asked"),
        other => panic!("expected invalid request, got {other:?}"),
    }
}

#[test]
fn first_wave_score_count_mismatch_is_refused() {
    let result = run("a", &hand_params(&[]), &Default::default(), |_| Ok(vec![]), |_| Ok(1), |_, _| Ok(1));
    match result {
        Err(FactExtractionError::InvalidRequest(message)) => assert_eq!(message, "finder loop scores differ from the windows asked"),
        other => panic!("expected invalid request, got {other:?}"),
    }
}

#[test]
fn packing_keeps_flagged_blocks_alone_and_emits_on_kind_change() {
    let blocks = [
        FactFinderLoopBlock { kind: "a".into(), start: 0, end: 1, lo: 0, hi: 1, targets: 1 },
        FactFinderLoopBlock { kind: "a".into(), start: 2, end: 3, lo: 1, hi: 2, targets: 1 },
        FactFinderLoopBlock { kind: "a".into(), start: 4, end: 5, lo: 2, hi: 3, targets: 3 },
        FactFinderLoopBlock { kind: "a".into(), start: 6, end: 7, lo: 3, hi: 4, targets: 1 },
        FactFinderLoopBlock { kind: "b".into(), start: 8, end: 9, lo: 4, hi: 5, targets: 1 },
    ];
    let result = pack("a b c d e", &blocks, &hand_params(&[("payload_budget", json!(3)), ("max_targets", json!(2))]),
        |_, text| Ok(if text.contains('b') { 4 } else { 1 })).unwrap();
    assert_eq!(result.iter().map(|p| p.text.as_str()).collect::<Vec<_>>(), ["a", "b", "c", "d", "e"]);
    assert_eq!(result.iter().map(|p| p.kind.as_str()).collect::<Vec<_>>(), ["a", "a", "a", "a", "b"]);
    assert_eq!(result.iter().map(|p| p.targets).collect::<Vec<_>>(), [1, 1, 3, 1, 1]);
    assert_eq!(result.iter().map(|p| p.oversize()).collect::<Vec<_>>(), [false, true, false, false, false]);
    assert_eq!(result.iter().map(|p| p.over_targets()).collect::<Vec<_>>(), [false, false, true, false, false]);
}

#[test]
fn words_use_scalar_offsets_and_only_four_cuts() {
    assert_eq!(words(" \t\r\n"), Vec::<FactFinderLoopWord>::new());
    assert_eq!(words(""), Vec::<FactFinderLoopWord>::new());
    assert_eq!(words("\t😀e\u{301}\r\nx\u{a0}y z"), vec![
        FactFinderLoopWord { start: 1, end: 4 },
        FactFinderLoopWord { start: 6, end: 9 },
        FactFinderLoopWord { start: 10, end: 11 },
    ]);
}
