use context_distill_lib::complete_content::ReferenceExpansionLimits;
use genius_locus_kit::EstateHandle;
use locus_kit::provenance::Sensitivity;
use serde_json::{json, Value};

use crate::v2::codec::V2InvalidArgument;

use super::{recipe_drawers::recipe_drawers, recipe_query::recipe_query, recipe_row::recipe_row};
use super::request_positive_integer::request_positive_integer;
use super::{
    scoped_filter, V2PreciseRecallFailure, V2RecallLensOperation,
    V2RecallLensRequest, V2RecipeRecallData,
};

/// Executes distilled recall with the dispatcher's settings-built or injected render bounds.
pub fn execute_distilled_recall(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &EstateHandle,
    request: &V2RecallLensRequest,
    now_millis: i64,
    limits: &ReferenceExpansionLimits,
) -> Result<V2RecipeRecallData, V2PreciseRecallFailure> {
    if request.operation != V2RecallLensOperation::RecallDistilled {
        return Err(V2PreciseRecallFailure::Unavailable);
    }
    // Every argument is checked before the first estate read, so a bad one is
    // `invalid_argument` even on an estate whose reads fail (Swift's order:
    // compression, preservation, the work limit, then the filter).
    let mut input = cognition_kit::DistilledRecallInput::with_limit(
        recipe_query(request)?,
        request_positive_integer(request, "limit").unwrap_or(20),
    );
    use context_distill_lib::learned_evidence_compression::{CompressionStrategy,PreservationPolicy};
    let scorer=crate::recall_token_scorer_registry::scorer(handle);
    input.compression_strategy = match request.optional_string("compression").unwrap_or(
        if scorer.is_some() { "learned_preferred" } else { "deterministic" }) {
        "deterministic"=>CompressionStrategy::Deterministic,
        "learned_preferred"=>CompressionStrategy::LearnedPreferred,
        "learned_required"=>CompressionStrategy::LearnedRequired,
        _=>return Err(V2PreciseRecallFailure::Invalid(V2InvalidArgument::new("$.compression", "Unknown compression strategy."))),
    };
    // Runner validation order: the preservation policy before the work limit.
    input.preservation_policy=match request.optional_string("preservation").unwrap_or("bounded") {
        "bounded"=>PreservationPolicy::Bounded,
        "complete_source_on_failure"=>PreservationPolicy::CompleteSourceOnFailure,
        _=>return Err(V2PreciseRecallFailure::Invalid(V2InvalidArgument::new("$.preservation", "Unknown preservation policy."))),
    };
    input.target_tokens=request_positive_integer(request,"target_tokens");
    input.compression_work_limit=request_positive_integer(request,"compression_work_limit").unwrap_or(16384);
    if input.compression_work_limit>16384 {
        return Err(V2PreciseRecallFailure::Invalid(V2InvalidArgument::new("$.compression_work_limit", "Maximum is 16384 input words.")));
    }
    input.filter = scoped_filter(request)?;
    let drawers = recipe_drawers(coordinator, handle)?;
    let mut counted_frame = locus_kit::filter::RecallFrame::new(vec![input.filter.clone()]);
    counted_frame.hydration_level = locus_kit::filter::HydrationLevel::Full;
    counted_frame.limit = Some(request_positive_integer(request, "limit").unwrap_or(20));
    crate::v2::report_withheld::recall(coordinator, handle, counted_frame, now_millis)
        .map_err(|_| V2PreciseRecallFailure::Unavailable)?;
    let output = cognition_kit::run_distilled_recall_with_compression(
        &input, coordinator, handle, now_millis, *limits, scorer.as_deref(),
    )
    .map_err(|_| V2PreciseRecallFailure::Unavailable)?;
    // The savings figure covers only the rows this response emits with a
    // distilled body: a withheld body (restricted, secret or unknown
    // provenance) or a dropped row counts on neither side, so the published
    // numbers describe the payload as sent (ARIA_MCP_SPEC.md §8.9 Structured
    // results). The recipe carries the per-match pair; the surface sums.
    let mut original_tokens: i64 = 0;
    let mut distilled_tokens: i64 = 0;
    let results = output
        .matches
        .iter()
        .filter_map(|matched| {
            drawers.get(&matched.id).map(|drawer| {
                let mut row = recipe_row(drawer, None, Some(matched.score), None, matched.span_hit.as_ref());
                if matches!(
                    Sensitivity::from_provenance_fail_closed(drawer.provenance),
                    Sensitivity::Normal | Sensitivity::Elevated
                ) {
                    let object = row.as_object_mut().expect("fixed recall row");
                    object.insert("distilled".to_owned(), json!(matched.text));
                    object.insert("representation".to_owned(), json!("distilled"));
                    original_tokens += matched.original_token_count;
                    distilled_tokens += matched.token_count;
                }
                row
            })
        })
        .collect();
    // Skim is not applied on this surface; the key stays absent.
    let savings = cognition_kit::measure_distilled_savings(original_tokens, distilled_tokens, None);
    let discrimination = format!("{:?}", output.discrimination).to_lowercase();
    let mut capabilities = serde_json::Map::new();
    if matches!(discrimination.as_str(), "low" | "medium") {
        capabilities.insert("discrimination".to_owned(), json!(discrimination));
    }
    capabilities.insert(
        "distillation".to_owned(),
        serde_json::to_value(&savings).expect("DistilledSavings serialises to plain JSON"),
    );
    if input.compression_strategy != CompressionStrategy::Deterministic {
        let receipts = output.compression_results.iter().flat_map(|receipt| {
            receipt.blocks.iter().filter_map(|block| {
                let drawer=drawers.get(&block.source_id)?;
                if !matches!(Sensitivity::from_provenance_fail_closed(drawer.provenance),
                    Sensitivity::Normal | Sensitivity::Elevated) {return None;}
                use context_distill_lib::learned_evidence_compression::CompressionStatus;
                let status=match receipt.status {CompressionStatus::Compressed=>"compressed",
                    CompressionStatus::Unchanged=>"unchanged",CompressionStatus::CompressionSkipped=>"compression_skipped",
                    CompressionStatus::BudgetUnmet=>"budget_unmet",CompressionStatus::Unavailable=>"unavailable"};
                let strategy=match receipt.strategy_applied {CompressionStrategy::Deterministic=>"deterministic",
                    CompressionStrategy::LearnedPreferred=>"learned_preferred",CompressionStrategy::LearnedRequired=>"learned_required"};
                let spans=block.original_spans.iter().map(|span|json!({"startScalar":span.start_scalar,
                    "endScalar":span.end_scalar,"startUTF8Byte":span.start_utf8_byte,"endUTF8Byte":span.end_utf8_byte})).collect::<Vec<_>>();
                let mut value=json!({"sourceID":block.source_id,"sourceRevision":block.source_revision,
                    "attribution":block.attribution,"status":status,"strategyApplied":strategy,
                    "requestedTokens":receipt.requested_tokens,"actualTokens":receipt.actual_tokens,
                    "tokenizerBudgetID":receipt.tokenizer_budget_id,"retainedSpans":spans});
                if let Some(reason)=&receipt.reason {value["reason"]=json!(reason);}
                if let Some(provider)=&receipt.provider_identity {value["providerIdentity"]=json!(provider);}
                Some(value)
            })
        }).collect::<Vec<_>>();
        capabilities.insert("compression".into(),json!(receipts));
    }
    Ok(V2RecipeRecallData { results, metadata: Some(Value::Object(capabilities)) })
}
