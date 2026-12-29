// `FactExtractionBatchWork`: one prepared fact-extraction batch. Its
// preparation and its run live in the pieces beside it.

use std::sync::Arc;

use fact_extraction_kit::FactExtractor;
use locus_kit::{drawer::Drawer, estate::Estate};
use queuekit::QueueCheckpointStore;

use crate::local_execution_eligibility::*;

mod eligibility;
mod peer_result_settles;
mod prepare_batch;
mod prepare_selection;
mod run;
mod run_sources;
mod undiscarded;
mod yield_to;

/// Owns immutable input snapshots and independent kit handles. Run outside the
/// resident coordinator mutex; storage transaction/queue CAS remain authoritative.
pub struct FactExtractionBatchWork {
    drawers: Vec<Drawer>,
    extractor: Arc<dyn FactExtractor>,
    recipe_id: String,
    qualifier: Option<Arc<dyn fact_extraction_kit::FactQualifier>>,
    qualification_policy: Option<fact_extraction_kit::FactQualificationPolicy>,
    language_hint: Option<String>,
    qualification_storage: Arc<dyn persistence_kit::Storage>,
    checkpoints: QueueCheckpointStore,
    estate: Estate,
    coordination: Option<crate::preferred_worker_control::PreferredWorkerContext>,
    upgrades:std::collections::BTreeMap<String,crate::preferred_worker::ProviderUpgradeTicket>,
    upgrade_contexts:std::collections::BTreeMap<String,crate::preferred_worker_control::PreferredWorkerContext>,
    execution_request:LocalExecutionRequest,
    local_execution_input:Option<LocalExecutionInputProvider>,
    local_mode:crate::preferred_worker::DeviceExecutionMode,
    derivations: crate::derivations::DerivationStore,
    estate_id: String,
    now: i64,
    traversed_forward: bool,
    _lease: queuekit::QueueCheckpointLease,
    /// Per-source in-flight fence (DutyLimits.fact_source_lease_seconds).
    source_lease_secs: f64,
    /// The estate's fact confidence floor, read when the batch was prepared
    /// (contract 2.0.0 C17). A candidate below it is dropped before staging
    /// and counted as a rejected candidate (`<template>:below_floor`).
    confidence_floor: f64,
    /// Test seam: runs with the source ID just before the refusal reset's
    /// conditional checkpoint write, so a test can move the checkpoint first
    /// and make that write lose its race. None in the product.
    pub(crate) before_refusal_reset: Option<Box<dyn Fn(&str) + Send + Sync>>,
    /// The batch's cancellation (`cancellation`), checked before each retried
    /// discard, each prefetch request's stage and each source.
    cancellation: fact_extraction_kit::FactBatchCancellation,
    yield_gate: Option<crate::ForegroundGate>,
}
