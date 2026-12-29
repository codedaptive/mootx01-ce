//! `TransferState`: the coordinator's jobs, plans and cancel requests.
//!
//! No test file of its own: a plain record with no behaviour; the
//! coordinator's tests check every transition it records.

use std::collections::{HashMap, HashSet};

use super::persisted_job::PersistedJob;
use super::transfer_plan_record::TransferPlanRecord;

/// Everything behind the coordinator's one lock.
pub struct TransferState {
    /// Keyed by job id; the job sidecar holds the same map.
    pub(super) jobs: HashMap<String, PersistedJob>,
    /// Keyed by the uuid half of the plan token.
    pub(super) plans: HashMap<String, TransferPlanRecord>,
    /// The jobs a cancel was asked of; a job reads it before and after its
    /// estate write.
    pub cancel_requested: HashSet<String>,
}
