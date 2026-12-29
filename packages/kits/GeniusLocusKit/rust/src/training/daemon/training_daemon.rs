// training/daemon/training_daemon.rs — the daemon: gate, pipeline and
// watermark, driven one `run_once` pass at a time.

use super::TrainingDaemonTick;
use crate::audit::UnifiedAuditLog;
use crate::matrix::{MatrixCalibrationRegistry, MatrixTier};
use crate::training::gate::TrainingThresholdGate;
use crate::training::pipeline::{EnrichmentPassResult, EnrichmentPipeline};
use substrate_types::hlc::HLC;

// MARK: - Daemon

#[derive(Clone, Debug)]
pub struct TrainingDaemon {
    pub gate: TrainingThresholdGate,
    pub pipeline: EnrichmentPipeline,
    watermark: HLC,
}

impl TrainingDaemon {
    pub fn new(gate: TrainingThresholdGate) -> Self {
        Self {
            gate,
            pipeline: EnrichmentPipeline::new(),
            watermark: HLC::new(0, 0, 0),
        }
    }

    pub fn with_pipeline(gate: TrainingThresholdGate, pipeline: EnrichmentPipeline) -> Self {
        Self {
            gate,
            pipeline,
            watermark: HLC::new(0, 0, 0),
        }
    }

    /// Reset the watermark. Used by callers that want the next tick
    /// to re-scan the full audit log.
    pub fn reset_watermark(&mut self) {
        self.watermark = HLC::new(0, 0, 0);
    }

    pub fn watermark(&self) -> HLC {
        self.watermark
    }

    /// Run one daemon pass over `log`. Dormant ticks return an empty
    /// pass result and leave the watermark untouched.
    pub fn run_once(
        &mut self,
        log: &UnifiedAuditLog,
        tier: &mut MatrixTier,
        calibration: &mut MatrixCalibrationRegistry,
    ) -> TrainingDaemonTick {
        let count = TrainingThresholdGate::transition_count(log);
        let decision = self.gate.decide(count);
        if !decision.is_active() {
            return TrainingDaemonTick {
                decision,
                pass_result: EnrichmentPassResult::empty(),
                watermark_after: self.watermark,
            };
        }
        let pass = self.pipeline.run(log, tier, calibration, self.watermark);
        self.watermark = pass.high_water_mark;
        TrainingDaemonTick {
            decision,
            pass_result: pass,
            watermark_after: self.watermark,
        }
    }
}
