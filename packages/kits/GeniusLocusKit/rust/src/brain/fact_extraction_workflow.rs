//! GLK owns extraction policy and progress. QueueKit stores opaque CAS-fenced
//! checkpoints; LocusKit owns the guarded atomic fact publication.
//!
//! This file holds the per-source checkpoint (`Progress`); the workflow's other
//! pieces live in the `fact_extraction_workflow/` folder beside it.
use fact_extraction_kit::{FactExtractionOutcome as Outcome, GroundedFactCandidate};
use serde::{Deserialize, Serialize};

mod checkpoint_ids;
mod fact_checkpoints;
mod fact_extraction_batch_work;
mod fact_extraction_source_status;
mod fact_extraction_work_status;
mod helpers;
mod progress;
mod recipe_identity;
mod restart_scope;
mod source_status;
mod sweep;
mod work_status;
mod work_status_until;
#[cfg(feature = "test-seams")]
mod work_status_until_for_testing;
mod workflow_recipe;
mod workflow_recipe_source;

pub use fact_extraction_batch_work::FactExtractionBatchWork;
pub use fact_extraction_source_status::FactExtractionSourceStatus;
pub use fact_extraction_work_status::FactExtractionWorkStatus;
pub(crate) use checkpoint_ids::{stream, undiscarded_job_id, undiscarded_stream, work_id};
pub(crate) use recipe_identity::RecipeIdentity;
pub(super) use workflow_recipe::workflow_recipe;
pub(crate) use workflow_recipe_source::workflow_recipe_source;

use helpers::{failure, sequenced_stamp, stamp};
use restart_scope::RestartScope;
use sweep::Sweep;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Progress {
    version: usize,
    source_id: String,
    source_digest: String,
    recipe_id: String,
    content_kind: i64,
    outcome: Outcome,
    next_start: usize,
    #[serde(rename = "nextStartUTF8Byte")]
    next_start_utf8_byte: usize,
    maximum_characters: usize,
    ready_to_publish: bool,
    #[serde(default)]
    partial_passes: usize,
    #[serde(default)]
    facts_filed_at: Option<i64>,
    candidates: Vec<GroundedFactCandidate>,
    #[serde(default)]
    typed: Option<crate::derivations::TypedFactProgress>,
    rejected_candidates: usize,
    attempts: usize,
    malformed_attempts: usize,
    #[serde(default)]
    coordination_first_owed_at: Option<i64>,
    next_attempt_at: f64,
    lease_until: f64,
    lease_token: String,
    reason: String,
    /// Consecutive publications refused because the source changed during
    /// inference (`SOURCE_CHANGED_DURING_EXTRACTION`); drives the refusal
    /// backoff. Absent when the source has not been refused since its last
    /// successful publication (and in checkpoints written before the field).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    source_change_refusals: Option<usize>,
    /// The source's adjective bitmap outside the state field, and its
    /// provenance bitmap, when this inference began with no output held.
    /// Inference that spans runs restarts if a later run reads other values,
    /// or if output is held with no pin (a checkpoint written before the pin).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    source_access: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    source_provenance: Option<i64>,
}

#[cfg(test)]
mod held_output_tests;
#[cfg(test)]
mod duty_order_tests;
#[cfg(test)]
mod run_sequence_tests;
#[cfg(test)]
mod blocked_reason_tests;
#[cfg(test)]
mod recipe_tests;
#[cfg(test)]
mod frozen_checkpoint_tests;
