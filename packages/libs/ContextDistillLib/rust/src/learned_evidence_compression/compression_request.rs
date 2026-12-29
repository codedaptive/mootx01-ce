//! `CompressionRequest`: the blocks, strategy and budget of one compression.

use super::attributed_evidence_block::AttributedEvidenceBlock;
use super::compression_strategy::CompressionStrategy;
use super::preservation_policy::PreservationPolicy;

#[derive(Clone, Debug)]
pub struct CompressionRequest {
    pub blocks: Vec<AttributedEvidenceBlock>, pub strategy: CompressionStrategy,
    pub target_tokens: usize, pub tokenizer_budget_id: String, pub work_limit: usize,
    pub preservation_policy: PreservationPolicy,
    pub query: Option<String>,
    pub retention_rate: Option<f64>,
}
