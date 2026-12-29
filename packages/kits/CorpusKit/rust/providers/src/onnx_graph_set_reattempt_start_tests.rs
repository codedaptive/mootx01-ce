// codechi:test rit
use std::time::Duration;

use corpus_kit::encoder::{ComputePlacement, EncoderError, PlacementUnit};
use model_runtime_kit::process_policy::EngineRefusalRule;

use super::super::test_graph_set::graph_set;

#[test]
fn deadline_contract_dead_due_set_reattempt_is_a_no_op() {
    let set = graph_set(EngineRefusalRule::FallBack, || false, || {},
        ComputePlacement::fallback(PlacementUnit::Gpu, "coreml", "busy"));
    set.gate.mark_dead_for_test("prediction did not return within 30.0 seconds");

    assert!(!set.reattempt_start(|| panic!("dead set must not read the clock")));
    assert_eq!(set.state.lock().unwrap().last_reattempt, None);
    set.reattempt_engine();
    assert_eq!(set.state.lock().unwrap().last_reattempt, None);
    assert_eq!(set.placement(), ComputePlacement::fallback(PlacementUnit::Gpu, "coreml", "busy"));
    assert_eq!(set.run(set.ladder.smallest(), Vec::new(), |_| Ok(())),
        Err(EncoderError::ModelDead("model-r: dead since prediction did not return within 30.0 seconds".into())));
}

#[test]
fn deadline_contract_live_due_set_starts_clock() {
    let set = graph_set(EngineRefusalRule::FallBack, || false, || {},
        ComputePlacement::fallback(PlacementUnit::Gpu, "coreml", "busy"));

    assert!(set.reattempt_start(|| Duration::from_secs(100)));
    assert_eq!(set.state.lock().unwrap().last_reattempt, Some(Duration::from_secs(100)));
    assert!(!set.reattempt_start(|| Duration::from_secs(130)));
    assert_eq!(set.state.lock().unwrap().last_reattempt, Some(Duration::from_secs(100)));
    assert!(set.reattempt_start(|| Duration::from_secs(160)));
    assert_eq!(set.state.lock().unwrap().last_reattempt, Some(Duration::from_secs(160)));
}

#[test]
fn deadline_contract_reattempt_clock_saturates_when_now_precedes_last() {
    let set = graph_set(EngineRefusalRule::FallBack, || false, || {},
        ComputePlacement::fallback(PlacementUnit::Gpu, "coreml", "busy"));
    set.state.lock().unwrap().last_reattempt = Some(Duration::from_secs(100));

    assert!(!set.reattempt_start(|| Duration::from_secs(90)));
    assert_eq!(set.state.lock().unwrap().last_reattempt, Some(Duration::from_secs(100)));
}
