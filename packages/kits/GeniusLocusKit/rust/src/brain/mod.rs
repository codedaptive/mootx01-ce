// brain/mod.rs — the GeniusLocusKit Brain layer.
//
// Conformance shape: the four-emission-class contract (architecture spec
// §11.1), the SignalEmission classTag vocabulary, and the single serial-lane
// drain ordering. The shared vectors live in `tests/scheduler_parity/`.
//
// No QueueKit is opened here: QueueKit is a Swift-only kit (decision
// `serialized standing-signal scheduling`). The serial lane is an
// in-process FIFO with the same drain guarantee: exactly one drainer per
// estate, jobs applied in submission order.

pub mod span_encode_duty;
pub mod fact_extraction_duty;
pub mod fact_extraction_workflow;
mod fact_extraction_permitted;
mod feature_enabled;
mod task_permitted;
#[cfg(any(test, feature = "test-seams"))]
mod permit_fact_extraction_for_testing;
#[cfg(any(test, feature = "test-seams"))]
mod install_span_encoder_for_testing;
#[cfg(any(test, feature = "test-seams"))]
mod turn_span_encoder_lane_off_for_testing;
#[cfg(any(test, feature = "test-seams"))]
mod span_rerank_head_for_testing;
pub mod fact_qualification_workflow;
pub mod fact_qualification_derivation;
pub mod anomaly_flag_sweep;
pub mod chest_rebin;
pub mod conflict_projection_pass;
pub mod conflict_projection_sweep;
pub mod review_queue;
pub mod tiered_contradiction_search;
pub mod meeting_decision_capture;
pub mod consolidation_cycle;
pub mod fingerprint_lane;
pub mod enrichment_stage;
mod enrichment_resolve;
mod update_enrichment_status;
pub mod event_lag_pairs;
pub mod scheduler;
pub mod signals;
pub mod end_of_day_tournament;

pub mod bounded_retraining;
pub mod duty_queue;
pub(crate) mod send_stamp;
#[cfg(any(test, feature = "test-seams"))]
mod dreaming_hlc_seam;
pub(crate) mod duty_claim_lease;
pub mod duty_census;
mod estate_coordinator_foreground_gate;
pub mod calm_schedule;
pub mod foreground_gate;
mod foreground_gate_queue_claim_gate;
mod foreground_gate_state;
pub mod foreground_ticket;
mod record_retrain_outcome;
mod retraining_budget;
mod basis_retrain_began;
mod basis_retrain_ended;
pub mod subject_backfill_wait;
pub(crate) mod subject_inadmissible_reason;
