//! `CycleAdmission`: one cycle's hold on the `CycleGate`.

use super::cycle_gate::CycleGate;

/// Proof that the holder's cycle has the gate. Dropping it releases the gate:
/// to the oldest waiter, or idle when nobody waits. Closing the gate does not
/// revoke it.
#[must_use = "the cycle holds the gate only while the admission lives"]
pub struct CycleAdmission<'a> {
    gate: &'a CycleGate,
}

impl<'a> CycleAdmission<'a> {
    pub(super) fn new(gate: &'a CycleGate) -> Self {
        Self { gate }
    }
}

impl Drop for CycleAdmission<'_> {
    fn drop(&mut self) {
        self.gate.release();
    }
}
