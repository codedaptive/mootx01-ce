//! `Admission`: one call admitted through a `StatsStore`'s `AdmissionGate`,
//! released when dropped.

use super::admission_gate::AdmissionGate;

/// An admitted call. While it lives, `close()` waits; dropping it (also during a
/// panic's unwind) releases the call.
#[must_use = "the call stays admitted only while the Admission lives: bind it with `let _admission`"]
pub(super) struct Admission<'a> {
    gate: &'a AdmissionGate,
}

impl<'a> Admission<'a> {
    /// Called by the gate only, after it counted the call in.
    pub(super) fn new(gate: &'a AdmissionGate) -> Self {
        Admission { gate }
    }
}

impl Drop for Admission<'_> {
    fn drop(&mut self) {
        self.gate.release();
    }
}
