//! The distilled-recall entry point with an optional learned scorer.

use context_distill_lib::complete_content::ReferenceExpansionLimits;
use context_distill_lib::learned_evidence_compression::{
    AttributedEvidenceBlock, CompressionRequest, CompressionResult, CompressionStatus,
    CompressionStrategy, TokenScorer, compress,
};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::hydration_representation::{
    estimated_token_count,
};
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
};
use locus_kit::filter::{HydrationLevel, RecallFrame};

use crate::error::DistilledRecallError;
use crate::room_resolution::hit_span;

use super::{classify_distilled_discrimination, DistilledMatch, DistilledRecallInput, DistilledRecallOutput};

/// Run distilled recall with an optional learned scorer and explicit caller inputs.
/// `now` is epoch milliseconds, forwarded to recall and the compressor; scorer
/// deadlines are `now + 30_000` milliseconds (saturating at the clock's upper bound).
/// `limits` reach ContextDistiller, whose v23 converter does not consume them.
/// Provider failure follows `input.preservation_policy`; required learning refuses
/// an `Unavailable` receipt (provider absent or failed, or the work or token budget
/// refused) with `DistilledRecallError::LearnedProviderUnavailable`
/// rather than returning a deterministic result. A GLK recall failure passes
/// through unchanged as `DistilledRecallError::Recall`.
pub fn run_distilled_recall_with_compression(
    input:&DistilledRecallInput, coord:&EstateCoordinator, handle:&EstateHandle, now:i64,
    limits:ReferenceExpansionLimits, scorer:Option<&dyn TokenScorer>,
) -> Result<DistilledRecallOutput,DistilledRecallError> {
    // The exact-search request shape (`moot_memory_search`): unionBest
    // mode, matrixAware fusion, full hydration. Compression happens after
    // recall, so it does not affect matching or ranking.
    let mut frame = RecallFrame::new(vec![input.filter.clone()]);
    frame.hydration_level = HydrationLevel::Full;
    frame.limit = Some(input.limit);
    let request = GLKRecallRequest::new(
        frame,
        GLKRecallMode::UnionBest,
        GLKRecallScoring::MatrixAware,
        input.limit,
        RecallFallbackPolicy::AllowDegraded,
        RecallOrigin::Internal,
    )
    .with_query_text(input.query.clone())
    // Door name for the trace rows and the developer signal log file name.
    .with_door("recall_distilled")
    // Sub-span scoring is off: an additive-cost stage this recipe does not
    // request. Every caller sets the switch explicitly.
    .with_sub_span_scoring(genius_locus_kit::recall::GLKSubSpanScoring::Off);
    let result = coord.recall_scored(handle, request, now)?;

    // Compress each fully hydrated hit inline through ContextDistillLib. The
    // deterministic v23 rendering also supplies the bounded learned fallback.
    // Each match carries estimates over its returned text and full content;
    // the ARIA surface sums both over the rows it emits.
    let mut matches: Vec<DistilledMatch> = Vec::new();
    let mut compression_results:Vec<CompressionResult>=Vec::new();
    for hit in &result.hits {
        let Some(drawer) = &hit.drawer else { continue };
        let fallback_result = context_distill_lib::distiller::ContextDistiller::new(limits)
            .distill_with_selection_budget(
                &context_distill_lib::input::DistillationInput::new(&drawer.content, ""),
                context_distill_lib::converter::ContextDistillConverter::IntentSpanV23Attributed, true);
        let fallback_text = if fallback_result.selection_details["compression_skipped"].as_bool() == Some(true) {
            drawer.content.clone()
        } else { fallback_result.ai_text };
        // Deterministic strategy: the v23 rendering is used directly. No model is involved.
        if input.compression_strategy==CompressionStrategy::Deterministic {
            let base = &fallback_text;
            matches.push(DistilledMatch {id:drawer.id.clone(),text:base.clone(),score:hit.score.final_score as f64,
                token_count:estimated_token_count(base),original_token_count:estimated_token_count(&drawer.content),
                parent_node_id:drawer.parent_node_id.clone(),span_hit:hit_span(hit)});
            continue;
        }
        let mut block=AttributedEvidenceBlock::new(&drawer.id,&drawer.id,&drawer.content,
            drawer.source_file.as_deref().unwrap_or(&drawer.id),
            vec![]);
        block.original_spans=vec![context_distill_lib::learned_evidence_compression::EvidenceSpan::new(
            0,drawer.content.chars().count(),0,drawer.content.len())];
        let exact_budget = scorer.and_then(|provider| provider.count_budget_tokens(&fallback_text).ok().flatten());
        let target=input.target_tokens.or(exact_budget).unwrap_or(1).max(1);
        let receipt=compress(&CompressionRequest::new(vec![block],input.compression_strategy,
            target,"cl100k_base",input.compression_work_limit.clamp(1,16384)).with_policy(input.preservation_policy)
                .with_query(&input.query),
            scorer,now,|original| AttributedEvidenceBlock::new(&original.source_id,
                &original.source_revision,&fallback_text,&original.attribution,vec![]));
        if input.compression_strategy==CompressionStrategy::LearnedRequired
            && receipt.status==CompressionStatus::Unavailable {
            // "unavailable" is Swift's fallback text (`receipt.reason ?? "unavailable"`).
            return Err(DistilledRecallError::LearnedProviderUnavailable(
                receipt.reason.clone().unwrap_or_else(||"unavailable".into())));
        }
        let text=receipt.blocks.first().map(|item|item.text.clone()).unwrap_or_else(||drawer.content.clone());
        compression_results.push(receipt);
        let token_count = estimated_token_count(&text);
        let original_token_count = estimated_token_count(&drawer.content);
        matches.push(DistilledMatch {
            id: drawer.id.clone(),
            text,
            token_count,
            original_token_count,
            score: hit.score.final_score as f64,
            parent_node_id: drawer.parent_node_id.clone(),
            span_hit: hit_span(hit),
        });
    }

    let scores: Vec<f64> = matches.iter().map(|m| m.score).collect();
    Ok(DistilledRecallOutput {
        discrimination: classify_distilled_discrimination(&scores),
        matches,
        compression_results,
    })
}
