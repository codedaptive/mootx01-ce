//! The gate duty passes yield to: a count of foreground calls in flight and
//! the latest instant one left, shared by every clone.

use std::sync::atomic::Ordering;
use std::sync::Arc;

use super::foreground_gate_state::ForegroundGateState;
use super::foreground_ticket::ForegroundTicket;

#[derive(Clone, Default, Debug)]
pub struct ForegroundGate(Arc<ForegroundGateState>);

impl ForegroundGate {
    /// Enter the gate; it stays busy until the returned ticket is dropped or left.
    pub fn enter(&self) -> ForegroundTicket {
        self.0.in_flight.fetch_add(1, Ordering::SeqCst);
        ForegroundTicket(Arc::clone(&self.0))
    }

    /// True while any ticket from this gate or a clone of it is held.
    pub fn is_busy(&self) -> bool {
        self.0.in_flight.load(Ordering::SeqCst) > 0
    }

    /// The latest instant a ticket left with `ForegroundTicket::leave`, or `None` when none has.
    pub fn last_left_millis(&self) -> Option<i64> {
        Some(self.0.last_left_millis.load(Ordering::SeqCst)).filter(|&millis| millis != i64::MIN)
    }
}
