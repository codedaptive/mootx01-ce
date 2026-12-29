//! `CompressionResult`: the compressed blocks and the receipt fields.

use std::collections::BTreeMap;
use super::attributed_evidence_block::AttributedEvidenceBlock;
use super::compression_status::CompressionStatus;
use super::compression_strategy::CompressionStrategy;
use super::evidence_span::EvidenceSpan;

#[derive(Clone, Debug, PartialEq)]
pub struct CompressionResult {
    pub blocks: Vec<AttributedEvidenceBlock>,
    pub retained_original_spans: BTreeMap<String, Vec<EvidenceSpan>>,
    pub requested_tokens: usize, pub actual_tokens: usize,
    pub tokenizer_budget_id: String, pub strategy_applied: CompressionStrategy,
    pub provider_identity: Option<String>, pub status: CompressionStatus,
    pub reason: Option<String>,
}
