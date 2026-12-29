// sub_span_scoring_outcome.rs: `SubSpanScoringOutcome`, the result of one scoring call.

use crate::content::CorpusContentId;
use std::collections::HashMap;

/// The result of one scoring call.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SubSpanScoringOutcome {
    /// Max-cosine ∈ [0,1] per candidate the call embedded at least one
    /// window for. Missing keys implicitly score 0.0.
    pub scores: HashMap<CorpusContentId, f32>,
    /// True when the aggregate window budget stopped the call before every
    /// window of every candidate was embedded. The per-record byte cap alone
    /// does not set it: the cap is a constant of the measure, the aggregate
    /// budget is a truncation of the candidate set.
    pub truncated: bool,
    /// The candidates the aggregate budget left without a single embedded
    /// window, in the caller's order. Their dense column stays at its stored
    /// value; the recall explainer names them.
    pub unscored_ids: Vec<CorpusContentId>,
    /// Sub-span `embed_float` calls the call made.
    pub windows_embedded: usize,
}
