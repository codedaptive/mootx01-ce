use super::{with_deferred_duty_checkpoints, DutyRunOutput, DutyWork};
use crate::brain::foreground_gate::ForegroundGate;

impl DutyWork {
    /// Runs the model phase with no coordinator borrow; checks `gate` before each page of model work and stops (yields) when busy.
    pub fn run(self, gate: &ForegroundGate) -> DutyRunOutput {
        let DutyWork { kind, jobs, lease, estate_storage, queue_checkpoints, wal_pages, phase } = self;
        let outcome = with_deferred_duty_checkpoints(estate_storage.as_deref(), queue_checkpoints.as_ref(), wal_pages,
            || phase.run(gate));
        DutyRunOutput { kind, jobs, lease, outcome }
    }
}
