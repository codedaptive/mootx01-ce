//! The `CompressionResult` built for a finished compression.

use std::collections::BTreeMap;
use super::attributed_evidence_block::AttributedEvidenceBlock;
use super::compression_request::CompressionRequest;
use super::compression_result::CompressionResult;
use super::compression_status::CompressionStatus;
use super::compression_strategy::CompressionStrategy;
use super::evidence_span::EvidenceSpan;
use super::token_scorer::TokenScorer;
use super::budget_count::budget_count_with_identity;

pub(super) fn receipt(request:&CompressionRequest,scorer:Option<&dyn TokenScorer>,blocks:Vec<AttributedEvidenceBlock>,
    strategy:CompressionStrategy,status:CompressionStatus,reason:Option<String>,
    provider:Option<String>)->CompressionResult {
    let mut retained=BTreeMap::<String,Vec<EvidenceSpan>>::new();
    for block in &blocks {retained.entry(block.source_id.clone()).or_default().extend(block.original_spans.clone());}
    let (actual,exact)=budget_count_with_identity(&blocks,scorer);
    CompressionResult {blocks,retained_original_spans:retained,requested_tokens:request.target_tokens,
        actual_tokens:actual,tokenizer_budget_id:if !exact && request.tokenizer_budget_id=="cl100k_base" {"whitespace-estimate".into()} else {request.tokenizer_budget_id.clone()},
        strategy_applied:strategy,provider_identity:provider,status,reason}
}
