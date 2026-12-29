// codechi:test zut
//! preference_window_conformance_tests.rs — conformance vector for the preference window.
//!
//! Conformance vector of 1,200 recall traces.
//!
//! Design:
//!   oldest 100 traces: drawer-X endorsed (used=true), sorted to front.
//!   next  100 traces:  drawer-Y dismissed (used=false).
//!   newest 1,000 traces: drawer-Y endorsed (used=true).
//!
//! Without window (all 1,200):
//!   X = 100e / 0d → BT ratio (100+1)/(0+1) = 101.
//!   Y = 1,000e / 100d → BT ratio (1,000+1)/(100+1) ≈ 9.9.
//!   → X ranks above Y (mutation control for the window).
//!
//! With PREFERENCE_TRACES_WINDOW_LIMIT = 1,000 (suffix of ascending recalled_at):
//!   Only Y-endorsement traces are in the window; X is absent.
//!   → Y ranks above X.

use locus_kit::recall_trace_item::RecallTraceItem;
use neuron_kit::autonomic_governor::PREFERENCE_TRACES_WINDOW_LIMIT;
use neuron_kit::preference_fitter_records::preference_fitter_records;
use neuron_kit::preference_producer::{compute_preference_scores, preference_outcomes, PreferenceRecord};
use neuron_kit::TournamentError;

use crate::preference_cap_test_support::{make_trace, max_preference_rooms_plus_one_vector, ts};

#[test]
fn preference_window_1000_trace_conformance_vector() {
    let _guard = crate::serial::shared();
    let mut traces: Vec<RecallTraceItem> = Vec::with_capacity(1_200);
    for i in 0_u32..100 {
        traces.push(make_trace(&format!("x-end-{i}"), "drawer-X", &ts(i), true));
    }
    for i in 0_u32..100 {
        traces.push(make_trace(&format!("y-dis-{i}"), "drawer-Y", &ts(100 + i), false));
    }
    for i in 0_u32..1_000 {
        traces.push(make_trace(&format!("y-end-{i}"), "drawer-Y", &ts(200 + i), true));
    }

    assert_eq!(traces.len(), 1_200, "vector must be exactly 1,200 traces");

    let all_records = preference_outcomes(&traces);
    let all_scores = compute_preference_scores(&all_records, 1_000_000.0)
        .expect("BT fit must succeed on well-formed records");
    let x_all = all_scores.get("drawer-X").copied().unwrap_or(0.0f32);
    let y_all = all_scores.get("drawer-Y").copied().unwrap_or(0.0f32);
    assert!(
        x_all > y_all,
        "mutation control: without window, X (100e/0d, BT ratio≈101) must outrank Y (1,000e/100d, BT ratio≈9.9); got X={x_all}, Y={y_all}"
    );

    let windowed_records = preference_fitter_records(&traces);
    let windowed_scores = compute_preference_scores(&windowed_records, 1_000_000.0)
        .expect("BT fit must succeed on windowed records");
    let x_windowed = windowed_scores.get("drawer-X").copied().unwrap_or(0.0f32);
    let y_windowed = windowed_scores.get("drawer-Y").copied().unwrap_or(0.0f32);
    assert!(
        y_windowed > x_windowed,
        "with 1,000-trace window, Y (1,000e/0d) must rank above absent X (strength 0.0); got X={x_windowed}, Y={y_windowed}"
    );
}

#[test]
fn preference_fitter_accepts_capped_records_uncapped_throws_too_many_competitors() {
    let _guard = crate::serial::shared();
    let traces = max_preference_rooms_plus_one_vector();

    match compute_preference_scores(&preference_outcomes(&traces), 1_000_000.0) {
        Err(TournamentError::TooManyCompetitors(n)) => assert_eq!(n, 201),
        other => panic!("expected TooManyCompetitors(201), got {other:?}"),
    }

    let scores = compute_preference_scores(&preference_fitter_records(&traces), 1_000_000.0)
        .expect("capped records must fit");
    assert_eq!(scores.len(), 200);
    assert!(scores.contains_key("drawer-200"));
    assert!(!scores.contains_key("drawer-199"));
}

#[test]
fn preference_fitter_records_caps_to_max_preference_rooms() {
    let records = preference_fitter_records(&max_preference_rooms_plus_one_vector());

    let expected_labels: Vec<String> = (0..199)
        .map(|i| format!("drawer-{i:03}"))
        .chain(std::iter::once("drawer-200".to_string()))
        .collect();
    let labels: Vec<String> = records.iter().map(|r| r.label.clone()).collect();
    assert_eq!(labels, expected_labels);

    let record = |label: &str| records.iter().find(|r| r.label == label).cloned();
    assert_eq!(
        record("drawer-200"),
        Some(PreferenceRecord { label: "drawer-200".to_string(), endorsements: 1, dismissals: 1 })
    );
    assert_eq!(
        record("drawer-000"),
        Some(PreferenceRecord { label: "drawer-000".to_string(), endorsements: 0, dismissals: 1 })
    );
}

#[test]
fn preference_window_limit_constant_parity() {
    // Pins the window limit at 1,000.
    assert_eq!(
        PREFERENCE_TRACES_WINDOW_LIMIT, 1_000,
        "PREFERENCE_TRACES_WINDOW_LIMIT must equal Swift's preferenceTracesWindowLimit = 1,000"
    );
}
