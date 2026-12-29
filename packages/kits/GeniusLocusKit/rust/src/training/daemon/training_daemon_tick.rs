// training/daemon/training_daemon_tick.rs — one tick's output: the gate
// decision, the enrichment pass result and the watermark after the tick.

use crate::training::gate::TrainingThresholdDecision;
use crate::training::pipeline::EnrichmentPassResult;
use substrate_types::hlc::HLC;

// MARK: - Tick

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TrainingDaemonTick {
    pub decision: TrainingThresholdDecision,
    pub pass_result: EnrichmentPassResult,
    pub watermark_after: HLC,
}
