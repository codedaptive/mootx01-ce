// training/daemon/training_daemon_report.rs — a tick tagged with its estate,
// plus the diagnostic title it reports under.

use super::TrainingDaemonTick;

// MARK: - Report

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TrainingDaemonReport {
    pub estate_id_bytes: [u8; 16],
    pub tick: TrainingDaemonTick,
}

impl TrainingDaemonReport {
    pub fn diagnostic_title(&self) -> &'static str {
        if self.tick.decision.is_active() {
            "training.daemon.active"
        } else {
            "training.daemon.dormant"
        }
    }
}
