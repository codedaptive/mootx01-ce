//! One foreground call's hold on the foreground gate.

use std::sync::atomic::Ordering;
use std::sync::Arc;

use super::foreground_gate_state::ForegroundGateState;

/// One foreground call's hold on the `ForegroundGate`; dropping it leaves the gate.
#[derive(Debug)]
pub struct ForegroundTicket(pub(super) Arc<ForegroundGateState>);

impl ForegroundTicket {
    /// Leave the gate at `now_millis`: the gate's last-left time becomes the later of its own and `now_millis`.
    pub fn leave(self, now_millis: i64) {
        self.0.last_left_millis.fetch_max(now_millis, Ordering::SeqCst);
    }
}

impl Drop for ForegroundTicket {
    fn drop(&mut self) {
        self.0.in_flight.fetch_sub(1, Ordering::SeqCst);
    }
}
