//! The distilled-recall output type.

use context_distill_lib::learned_evidence_compression::CompressionResult;

use super::{DistilledDiscriminationLevel, DistilledMatch};

/// Result of one distilled-recall search.
#[derive(Debug, Clone, PartialEq)]
pub struct DistilledRecallOutput {
    pub matches: Vec<DistilledMatch>,
    pub discrimination: DistilledDiscriminationLevel,
    pub compression_results: Vec<CompressionResult>,
}
