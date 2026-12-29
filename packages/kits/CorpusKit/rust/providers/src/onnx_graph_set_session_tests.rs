// codechi:test rit
use corpus_kit::encoder::{ComputePlacement, EncoderError, PlacementUnit};
use model_runtime_kit::process_policy::EngineRefusalRule;

use super::super::test_graph_set::graph_set;

#[test]
fn a_gpu_set_under_wait_with_a_refusal_bars_its_next_shape() {
    let set = graph_set(EngineRefusalRule::Wait, || true, || {}, ComputePlacement::on(PlacementUnit::Gpu, "coreml"));
    assert_eq!(set.session(set.ladder.smallest()).err(),
        Some(EncoderError::EngineRefused(model_runtime_kit::process_policy::GPU_LOAD_BARRED.into())));
}
