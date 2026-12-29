//! `CompressionRequest`'s constructor and builder methods.

use super::attributed_evidence_block::AttributedEvidenceBlock;
use super::compression_request::CompressionRequest;
use super::compression_strategy::CompressionStrategy;
use super::preservation_policy::PreservationPolicy;

impl CompressionRequest {
    pub fn new(blocks: Vec<AttributedEvidenceBlock>, strategy: CompressionStrategy,
        target_tokens: usize, tokenizer_budget_id: &str, work_limit: usize) -> Self {
        Self { blocks, strategy, target_tokens, tokenizer_budget_id: tokenizer_budget_id.into(),
            work_limit, preservation_policy: PreservationPolicy::Bounded, query:None, retention_rate:None }
    }
    pub fn with_retention_rate(mut self, rate:f64)->Self { self.retention_rate=Some(rate); self }
    pub fn with_policy(mut self, policy: PreservationPolicy) -> Self { self.preservation_policy = policy; self }
    pub fn with_query(mut self,query:impl Into<String>)->Self {self.query=Some(query.into());self}
}
