//! The deterministic fallback result for a failed or skipped learned compression.

use super::attributed_evidence_block::AttributedEvidenceBlock;
use super::compression_request::CompressionRequest;
use super::compression_result::CompressionResult;
use super::compression_status::CompressionStatus;
use super::compression_strategy::CompressionStrategy;
use super::preservation_policy::PreservationPolicy;
use super::token_scorer::TokenScorer;
use super::budget_count::budget_count;
use super::receipt::receipt;

pub(super) fn fallback<F>(request:&CompressionRequest,scorer:Option<&dyn TokenScorer>,deterministic:&F,reason:&str)->CompressionResult
where F:Fn(&AttributedEvidenceBlock)->AttributedEvidenceBlock {
    if request.strategy==CompressionStrategy::LearnedRequired {
        return receipt(request,scorer,request.blocks.clone(),CompressionStrategy::LearnedRequired,
            CompressionStatus::Unavailable,Some(reason.into()),None);
    }
    if request.strategy!=CompressionStrategy::Deterministic
        && request.preservation_policy==PreservationPolicy::CompleteSourceOnFailure {
        return receipt(request,scorer,request.blocks.clone(),CompressionStrategy::Deterministic,
            CompressionStatus::CompressionSkipped,Some(reason.into()),None);
    }
    let blocks=request.blocks.iter().map(deterministic).collect::<Vec<_>>();
    let count=budget_count(&blocks,scorer);
    receipt(request,scorer,blocks,CompressionStrategy::Deterministic,
        if count>request.target_tokens {CompressionStatus::BudgetUnmet} else {CompressionStatus::Compressed},
        Some(reason.into()),None)
}
