//! `EstateCoordinator::foreground_gate`: the coordinator's foreground gate.

use super::foreground_gate::ForegroundGate;
use crate::coordinator::EstateCoordinator;

impl EstateCoordinator {
    /// A clone of the gate the duty drains yield to, for a host to enter before it locks the coordinator.
    pub fn foreground_gate(&self) -> ForegroundGate {
        self.foreground_gate.clone()
    }
}
