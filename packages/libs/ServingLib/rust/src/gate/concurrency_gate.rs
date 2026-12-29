use std::sync::{Arc, Mutex, OnceLock};

use super::gate_state::GateState;
use super::{FifoSlots, GateLivenessMonitor};

pub struct ConcurrencyGate {
    pub max_concurrent: usize,
    pub max_queued: usize,
    pub(super) state: Mutex<GateState>,
    pub(super) slots: FifoSlots,
    pub(super) liveness: OnceLock<Arc<GateLivenessMonitor>>,
}
