// codechi:test rit
use std::time::Duration;

use corpus_kit::encoder::{ComputePlacement, EncoderError, PlacementUnit};
use model_runtime_kit::process_policy::EngineRefusalRule;

use super::super::OnnxGraphSet;

#[derive(Debug, PartialEq, Eq)]
struct Marker;

fn graph_set() -> OnnxGraphSet {
    let set = super::super::test_graph_set::graph_set(EngineRefusalRule::FallBack, || false, || {},
        ComputePlacement::fallback(PlacementUnit::Gpu, "coreml", "busy"));
    {
        let mut state = set.state.lock().unwrap();
        state.last_reattempt = Some(Duration::from_secs(42));
        state.generation = 7;
    }
    set
}

fn lists() -> Vec<u8> {
    vec![1u8, 2u8]
}

#[test]
fn deadline_contract_reattempt_finishing_after_death_installs_nothing() {
    let set = graph_set();
    let mut loads = 0;
    let mut installs = 0;
    set.reattempt_lists(lists(), |_| {
        loads += 1;
        set.gate.mark_dead_for_test("prediction threw an error");
        Ok(Ok(Marker))
    }, |_, _, _: Marker| installs += 1);

    assert_eq!(loads, 1);
    assert_eq!(installs, 0);
    let state = set.state.lock().unwrap();
    assert_eq!(state.placement, ComputePlacement::fallback(PlacementUnit::Gpu, "coreml", "busy"));
    assert_eq!(state.generation, 7);
    assert_eq!(state.last_reattempt, Some(Duration::from_secs(42)));
    assert!(state.sessions.is_empty());
    drop(state);
    assert_eq!(set.run(set.ladder.smallest(), Vec::new(), |_| Ok(())),
        Err(EncoderError::ModelDead("model-r: dead since prediction threw an error".into())));
}

#[test]
fn deadline_contract_reattempt_failing_after_death_keeps_reason() {
    let set = graph_set();
    let mut loads = 0;
    let mut installs = 0;
    set.reattempt_lists(lists(), |_| {
        loads += 1;
        set.gate.mark_dead_for_test("prediction threw an error");
        Ok(Err("engine said no".into()))
    }, |_, _, _: Marker| installs += 1);

    assert_eq!(loads, 1);
    assert_eq!(installs, 0);
    assert_eq!(set.placement(), ComputePlacement::fallback(PlacementUnit::Gpu, "coreml", "busy"));
}

#[test]
fn deadline_contract_reattempt_meeting_dead_gate_stops() {
    let set = graph_set();
    let mut loads = 0;
    let mut installs = 0;
    set.reattempt_lists(lists(), |_| {
        loads += 1;
        Err(EncoderError::ModelDead("model-r: dead since x".into()))
    }, |_, _, _: Marker| installs += 1);

    assert_eq!(loads, 1);
    assert_eq!(installs, 0);
    let state = set.state.lock().unwrap();
    assert_eq!(state.placement, ComputePlacement::fallback(PlacementUnit::Gpu, "coreml", "busy"));
    assert_eq!(state.last_reattempt, Some(Duration::from_secs(42)));
    assert_eq!(state.generation, 7);
    assert!(state.sessions.is_empty());
}

#[test]
fn deadline_contract_live_reattempt_installs_a_clean_session() {
    let set = graph_set();
    let mut loads = 0;
    let mut installed = Vec::new();
    set.reattempt_lists(lists(), |_| {
        loads += 1;
        Ok(Ok(Marker))
    }, |_, list, marker| installed.push((list, marker)));

    assert_eq!(loads, 1);
    assert_eq!(installed, vec![(1, Marker)]);
}

#[test]
fn deadline_contract_live_reattempt_failure_continues_in_order() {
    let set = graph_set();
    let mut loaded = Vec::new();
    let mut installed = Vec::new();
    set.reattempt_lists(lists(), |list| {
        loaded.push(*list);
        if *list == 1 { Ok(Err("engine said no".into())) } else { Ok(Ok(Marker)) }
    }, |state, list, marker| {
        assert_eq!(state.placement, ComputePlacement::fallback(PlacementUnit::Gpu, "coreml", "engine said no"));
        installed.push((list, marker));
    });

    assert_eq!(loaded, vec![1, 2]);
    assert_eq!(installed, vec![(2, Marker)]);
}
