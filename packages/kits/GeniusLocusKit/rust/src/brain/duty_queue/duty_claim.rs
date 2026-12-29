use super::{DutyDrainReport, DutyWork};

/// What `claim_duty` found: a drain that settled under the coordinator, or claimed work whose
/// model phase runs without it.
pub enum DutyClaim {
    /// Nothing to run: the drain's report, as `drain_duty` returns it.
    Settled(DutyDrainReport),
    /// Claimed jobs: run them (`DutyWork::run`), then commit the output (`commit_duty`).
    Work(DutyWork),
}
