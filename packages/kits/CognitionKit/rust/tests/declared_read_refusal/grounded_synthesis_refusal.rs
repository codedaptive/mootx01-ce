// codechi:test rit
use std::collections::HashMap;

use cognition_kit::run_grounded_synthesis_with_provenance_gate_and_scoring;
use genius_locus_kit::recall::GLKRecallScoring;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::filter::Filter;
use neuron_kit::RecallFrameTuning;

use crate::serial::global_lock;

use super::support::{capture_at, full_frame, open_estate, substrate_error, LIMIT, NOW, RECALL_NOW};

/// Tuning read refusal: with the default tuning, grounded synthesis reads the
/// provisioned recall tuning first. On a quiesced handle that read fails, and
/// the error must propagate under the label "provisioned_recall_tuning", not
/// fall back to the default and fail later under "recall".
///
/// No Swift twin in CognitionKit: the Swift tuning read is inside NeuronKit
/// (`packages/kits/NeuronKit/Sources/NeuronKit/HybridRecall.swift`), outside
/// this zone.
///
/// Holds `serial::global_lock`: grounded synthesis emits the recipe-run metric
/// that `cognitionkit_telemetry_tests` counts.
///
/// Drives the entry point the shipping caller uses: AriaMcpKit's v2
/// orchestration lower (`orchestration_lower.rs`) calls
/// `run_grounded_synthesis_with_provenance_gate_and_scoring` with the default
/// tuning, a query, `cap = Some(limit)` and `GLKRecallScoring::MatrixAware`.
#[test]
fn grounded_synthesis_surfaces_tuning_read_refusal() {
    let _guard = global_lock();
    let mut estate = open_estate();
    capture_at(
        &estate,
        NOW,
        "ledger",
        "ledger reconciliation closed the March batch",
        AdjectiveSensitivity::Normal,
    );
    estate.coord.quiesce(&estate.handle).expect("quiesce the estate");

    let result = run_grounded_synthesis_with_provenance_gate_and_scoring(
        &estate.coord,
        &estate.handle,
        full_frame(Filter::Unconfirmed, 20),
        RecallFrameTuning::default(),
        RECALL_NOW,
        &HashMap::new(),
        &["ledger".to_string()],
        Some(LIMIT),
        Some("ledger reconciliation"),
        GLKRecallScoring::MatrixAware,
    );
    let err = substrate_error(result);
    assert_eq!(
        err.operation, "provisioned_recall_tuning",
        "the tuning read error must propagate under its own label; got {err:?}"
    );
}
