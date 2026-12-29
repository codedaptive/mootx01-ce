// PlanInputs: everything RecallFetchPlan::make reads.

use std::collections::HashMap;

use locus_kit::filter::HydrationLevel;

use crate::recall::GLKRecallScoring;
use crate::recall_ranker::RecallFormula;

use super::RecallFetchKey;

/// Everything `RecallFetchPlan::make` reads.
#[derive(Debug, Clone)]
pub struct PlanInputs {
    pub frontier_k: usize,
    /// The lexical lane's depth: `LEXICAL_DEPTH` outside tests.
    pub lexical_depth: usize,
    pub scoring: GLKRecallScoring,
    pub hydration: HydrationLevel,
    pub shape_formula: Option<RecallFormula>,
    pub shape_parameters: HashMap<String, f32>,
    pub door: Option<String>,
    pub by_door: Option<i64>,
    pub manifest_formula: Option<RecallFormula>,
    pub manifest_parameters: HashMap<String, f32>,
    pub developer_log: bool,
    pub rerank_apply: bool,
    pub corpus_present: bool,
    pub vector_store_present: bool,
    pub has_query_text: bool,
    pub query_engram_present: bool,
    pub query_fingerprint_present: bool,
    pub scope_named: bool,
    pub span_available: bool,
    pub fetch_key: RecallFetchKey,
}
