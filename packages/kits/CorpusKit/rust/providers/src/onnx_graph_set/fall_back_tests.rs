// codechi:test rit
use std::sync::atomic::{AtomicUsize, Ordering};

use corpus_kit::encoder::{ComputePlacement, EncoderError, PlacementUnit};
use model_runtime_kit::process_policy::EngineRefusalRule;

use super::super::test_graph_set::graph_set;

static FALL_BACK_NOTED: AtomicUsize = AtomicUsize::new(0);

#[test]
fn a_fall_back_under_wait_notes_the_refusal_through_the_set() {
    let set = graph_set(EngineRefusalRule::Wait, || false, || { FALL_BACK_NOTED.fetch_add(1, Ordering::SeqCst); },
        ComputePlacement::on(PlacementUnit::Gpu, "coreml"));
    assert_eq!(set.fall_back("busy".into(), 0), Err(EncoderError::EngineRefused("busy".into())));
    assert_eq!(FALL_BACK_NOTED.load(Ordering::SeqCst), 1);
}
