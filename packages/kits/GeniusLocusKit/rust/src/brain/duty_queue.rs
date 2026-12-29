//! duty_queue.rs — the patient form of the estate's row-debt duties.
//!
//! Producer: `enqueue_duty` sends one job when the estate owes work on that
//! duty and this process has not already queued one (single occupancy per
//! estate and duty; a duplicate after a restart is harmless because batches
//! are idempotent). Drainer: `drain_duty` claims the stream's jobs under the
//! duty's claim lease (brain/duty_claim_lease.rs), runs one batch for them,
//! replies done, and re-enqueues while debt remains so the stream carries the
//! work forward. The resident queues every owed resident duty before its
//! signal tick; `pay_duty_until_settled` is the settle loop, the bulk path (`mootx01 drain`,
//! `mootx01 upgrade`); `pay_duty_until_settled_clocked` runs it against an
//! optional caller clock and waits out a near fact-extraction retry.
//! "Impatient" names only the single-record write mode, never a duty
//! (§ DUTY_LIFECYCLE).

mod drain_duty_split;
mod duty_checkpoint_wal_pages;
mod duty_claim;
mod duty_drain_report;
mod duty_drain_report_settle_total;
mod duty_kind;
mod duty_limits;
mod duty_limits_by_handle;
mod duty_model_outcome;
mod duty_model_phase;
mod duty_model_phase_run;
mod duty_paid;
mod duty_pass_requeues;
mod duty_pass_settles_calm;
mod duty_queued;
mod duty_retrain_outcome;
mod duty_run_output;
mod duty_step_may_continue;
#[cfg(any(test, feature = "test-seams"))]
mod duty_step_probe;
mod duty_work;
mod duty_work_run;
mod estate_coordinator_claim_duty;
mod estate_coordinator_claim_duty_body;
mod estate_coordinator_claim_duty_jobs;
mod estate_coordinator_commit_duty;
mod estate_coordinator_commit_duty_body;
mod estate_coordinator_commit_span_encode_duty;
mod estate_coordinator_drain_duty;
mod estate_coordinator_duty_calm_gate;
mod estate_coordinator_duty_checkpoint_targets;
mod estate_coordinator_duty_debt;
mod estate_coordinator_duty_entry_stand_down;
mod estate_coordinator_duty_limits;
mod estate_coordinator_duty_outcome_paid;
mod estate_coordinator_enqueue_duty;
mod estate_coordinator_enqueue_retrain_basis;
mod estate_coordinator_fact_extraction_lease_held_elsewhere;
mod estate_coordinator_note_facts_published;
mod estate_coordinator_note_pending_retrain_reason;
mod estate_coordinator_pay_duty;
mod estate_coordinator_pay_duty_clocked;
mod estate_coordinator_prepare_duty_model_phase;
mod estate_coordinator_prepare_lattice_score_phase;
mod estate_coordinator_prepare_retrain_basis_phase;
mod estate_coordinator_prepare_root_rebuild_work;
mod estate_coordinator_release_duty_jobs;
mod estate_coordinator_send_duty_job;
mod estate_coordinator_settle_duty_calm;
mod estate_coordinator_settle_duty_drain;
mod retrain_basis_reason;
mod root_rebuild_may_continue;
#[cfg(any(test, feature = "test-seams"))]
mod root_rebuild_step_probe;
mod with_deferred_duty_checkpoints;
mod yielded_retrain;

pub use drain_duty_split::drain_duty_split;
pub use duty_checkpoint_wal_pages::DUTY_CHECKPOINT_WAL_PAGES;
pub use duty_claim::DutyClaim;
pub use duty_drain_report::DutyDrainReport;
pub use duty_kind::DutyKind;
pub use duty_limits::DutyLimits;
pub use duty_limits_by_handle::DutyLimitsByHandle;
pub use duty_queued::DutyQueued;
pub use duty_retrain_outcome::DutyRetrainOutcome;
pub use duty_run_output::DutyRunOutput;
pub(crate) use duty_step_may_continue::duty_step_may_continue;
#[cfg(any(test, feature = "test-seams"))]
pub use duty_step_probe::set_duty_step_probe;
pub use duty_work::DutyWork;
pub use retrain_basis_reason::RetrainBasisReason;
#[cfg(any(test, feature = "test-seams"))]
pub use root_rebuild_step_probe::set_root_rebuild_step_probe;
use duty_model_outcome::DutyModelOutcome;
use duty_model_phase::DutyModelPhase;
use duty_paid::DutyPaid;
use yielded_retrain::YieldedRetrain;
pub(crate) use with_deferred_duty_checkpoints::with_deferred_duty_checkpoints;

#[cfg(test)]
mod duty_model_phase_run_tests;
#[cfg(test)]
mod duty_pass_settles_calm_tests;
#[cfg(test)]
mod root_rebuild_may_continue_tests;
