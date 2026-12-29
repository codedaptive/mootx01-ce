//! `DistillationInput`: the two source inputs of every distillation candidate.

use serde::{Deserialize, Serialize};

/// The two source inputs for every distillation candidate.
///
/// `original` is the raw source text the classifier and reducers operate on.
/// `enrichment_trailer` is the structured suffix appended by the production
/// pipeline; the intent-span candidate filters it, the others carry it unchanged.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DistillationInput {
    /// Raw source text. Unicode code points are the index unit — mirrors
    /// Python's ``len(original)`` which counts code points, not bytes.
    pub original: String,

    /// Structured enrichment trailer from the production pipeline.
    /// May be empty for records that were produced without an enrichment
    /// pass.
    pub enrichment_trailer: String,
}
