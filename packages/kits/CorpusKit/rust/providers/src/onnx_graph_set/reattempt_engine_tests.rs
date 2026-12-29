// codechi:test rit
use std::cell::Cell;

use model_runtime_kit::RungFailure;

use super::reattempt_failure;

#[test]
fn only_a_refused_rung_is_noted_and_every_reason_is_kept() {
    for (row, failure, expected_reason, expected_notes) in [
        ("refused", RungFailure::Refused("engine busy".to_string()), "engine busy", 1),
        ("absent", RungFailure::Absent("no coreml provider".to_string()), "no coreml provider", 0),
        ("failed", RungFailure::Failed("graph missing".to_string()), "graph missing", 0),
        ("asset", RungFailure::Asset("model file is not a valid graph".to_string()), "model file is not a valid graph", 0),
    ] {
        let notes = Cell::new(0);
        let reason = reattempt_failure(failure, || {
            notes.set(notes.get() + 1);
            true
        });
        assert_eq!(reason, expected_reason, "{row}");
        assert_eq!(notes.get(), expected_notes, "{row}");
    }
}

#[cfg(target_os = "macos")]
#[test]
fn a_reattempt_skips_a_missing_engine_entry_and_compiles_nothing_at_use() {
    use corpus_kit::encoder::{ComputePlacement, PlacementUnit};
    use model_runtime_kit::process_policy::EngineRefusalRule;

    let set = super::super::test_graph_set::graph_set(EngineRefusalRule::FallBack, || false, || {},
        ComputePlacement::on(PlacementUnit::Gpu, "coreml"));
    set.reattempt_engine();
    assert_eq!(set.placement(), ComputePlacement::fallback(PlacementUnit::Gpu, "coreml",
        "neural-engine: compiled entry missing; not compiled at use"));
}
