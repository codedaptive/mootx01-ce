//! `RerankDirective` — the cross-encoder portion of a recall strategy
//! decision, carried on the recall request.
//!
//! It lives in CorpusKit so GeniusLocusKit (which consumes it) and the ARIA
//! surfaces (which will one day construct it) share one type. The directive
//! says WHETHER to rerank and WITH WHICH packaged profile; it carries no
//! benchmark type, gold answer, expected identifier or difficulty guess. An
//! absent directive means bypass.

mod rerank_action;
mod rerank_directive_impl;
mod rerank_requirement;

use serde::{Deserialize, Serialize};

pub use rerank_action::RerankAction;
pub use rerank_requirement::RerankRequirement;

/// Whether the recall request asks for cross-encoder reranking.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RerankDirective {
    /// Bypass or apply.
    pub action: RerankAction,
    /// The packaged profile to apply (`CrossEncoderProfile::model_id`). The
    /// stage degrades with reason `profile_unknown` when it names a profile
    /// this build does not package.
    #[serde(rename = "profile_id")]
    pub profile_id: String,
    /// Optional diagnostic code from whoever decided; echoed in the recall
    /// report, never interpreted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Whether a missing or degraded lower seam is an ordinary degradation or
    /// an operational unavailability for this request.
    #[serde(default, skip_serializing_if = "is_best_effort")]
    pub requirement: RerankRequirement,
}

fn is_best_effort(value: &RerankRequirement) -> bool {
    *value == RerankRequirement::BestEffort
}
