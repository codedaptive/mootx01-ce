//! `execute_memory_search_under`: `moot_memory_search` under the sensitivity
//! ceiling a [`V2CeilingSource`] gives.

use serde::Serialize;
use serde_json::Value;

use serving_lib::JSONRPCError;
use crate::v2::codec::canonical_uuid;
use crate::v2::fetch::fetch;
use crate::v2::jsonrpc_internal::jsonrpc_internal;
use crate::v2::render::{compact_text, success};

use super::context_for::context_for;
use super::meta_for::meta_for;
use super::tool_names::MEMORY_SEARCH_TOOL;
use super::v2_ceiling_source::V2CeilingSource;
use super::v2_compact_memory::V2CompactMemory;
use super::v2_core_memory_dependencies::V2CoreMemoryDependencies;
use super::v2_core_memory_operation::V2CoreMemoryOperation;
use super::v2_memory_search_request::V2MemorySearchRequest;

/// [`execute_memory_search`](fn@super::execute_memory_search) under the sensitivity ceiling `source` gives: the
/// live ledger's (`LiveGrant`) or one the caller fixes (`Fixed`). A `Some`
/// ceiling filters every row above it.
pub(crate) fn execute_memory_search_under(request: V2MemorySearchRequest, dependencies: &V2CoreMemoryDependencies<'_>, source: V2CeilingSource) -> Result<Value, JSONRPCError> {
    let meta = meta_for(&dependencies.meta, super::super::operation::V2OperationEffect::Read);
    let context = context_for(request.estate_id, dependencies, source);
    if let Err(failure) = dependencies.authorization.authorize(V2CoreMemoryOperation::Search, &context) {
        return Ok(failure.render(MEMORY_SEARCH_TOOL, &meta));
    }
    match dependencies.service.search_memories(&context, &request) {
        Ok(mut result) => {
            // Safety clamp: the estate adapter should already respect limit but
            // we enforce it here to protect callers from an over-returning adapter.
            result.rows.truncate(request.limit);
            for row in &mut result.rows {
                row.fetch = fetch(row.memory_id);
                // 512-scalar compact form is the frozen v2 contract; subject and context
                // must carry identical text across both ports.
                if let Some(subj) = &row.subject {
                    row.subject = Some(compact_text(subj));
                }
                if let Some(ctx) = &row.context {
                    row.context = Some(compact_text(ctx));
                }
                if let Some(excerpt) = &row.excerpt {
                    row.excerpt = Some(compact_text(excerpt));
                }
            }
            dependencies.surfaced_recall_ledger.record_surfaced(
                &result.rows.iter().map(|row| canonical_uuid(row.memory_id)).collect::<Vec<_>>(),
                context.now_millis / 1_000,
            );
            let count = result.rows.len();
            let found_part = format!("found {} candidate {}", count, if count == 1 { "memory" } else { "memories" });

            // Build compact text. For answer:never the header is just found_part.
            // For answer:always|auto, prepend the packager block header lines before
            // found_part.
            let mut compact = if let Some(ref block) = result.answer_block {
                let mut lines: Vec<String> = Vec::new();
                if !block.text.is_empty() {
                    lines.push(format!("answer: {}", block.text));
                }
                lines.push(format!("confidence: {}", block.confidence));
                if !block.citation_ids.is_empty() {
                    let cit = block.citation_ids.iter().take(5).cloned().collect::<Vec<_>>().join(", ");
                    lines.push(format!("citations: {cit}"));
                }
                // Use {:?} (Debug format) for f64 to match Swift's shortest-form
                // double representation: 1.0 → "1.0", 0.8 → "0.8".
                // Rust's Display ({}) formats whole-number f64 without the
                // decimal point (1.0 → "1"), which diverges from Swift's output.
                lines.push(format!(
                    "signals: margin={:?} lane_agreement={:?} dense_spread={:?} containment={}",
                    block.signals_m1, block.signals_m2, block.signals_m3, block.signals_m4,
                ));
                format!("{}\n{}", lines.join("\n"), found_part)
            } else {
                found_part
            };

            // Discrimination is opt-in. Low and medium are rendered before any
            // degradation line; high, single, and not-found remain silent.
            if request.explain == Some(true) {
                let scores: Vec<f64> = result.rows.iter().filter_map(|r| r.score).collect();
                let mut disc = crate::recall_discrimination::classify(&scores);
                // A lexical-only ranking cannot support a high verdict.
                if crate::recall_discrimination::dense_lane_dark(result.span_rerank_registered)
                    && matches!(disc, crate::recall_discrimination::DiscriminationLevel::High)
                {
                    disc = crate::recall_discrimination::DiscriminationLevel::Medium;
                }
                match disc {
                    crate::recall_discrimination::DiscriminationLevel::Low
                    | crate::recall_discrimination::DiscriminationLevel::Medium => {
                        compact.push('\n');
                        compact.push_str(crate::recall_discrimination::result_line(disc));
                    }
                    _ => {}
                }
            }

            // retrieval: degraded — emit AFTER discrimination, matching the S1
            // surface control line order (ResultComposer.controlLines §3 follows §1).
            // rrf on unionBest records "unionBest.rrf" in degraded_stages; matrixAware
            // runs cleanly with no degradation — the difference discriminates door=rrf
            // from door=matrixAware in the door discriminating assertion.
            if !result.degraded_stages.is_empty() {
                compact.push('\n');
                compact.push_str(&crate::result_composer::degraded_line(&result.degraded_stages));
            }

            // Build answer data for the structured response field.
            let answer_data = result.answer_block.map(|block| SearchAnswerData {
                text: block.text,
                confidence: block.confidence,
                citations: block.citation_ids,
                signals: SearchSignalsData {
                    margin: block.signals_m1,
                    lane_agreement: block.signals_m2,
                    dense_spread: block.signals_m3,
                    containment: block.signals_m4,
                },
            });

            success(MEMORY_SEARCH_TOOL, &SearchData { results: result.rows, answer: answer_data }, &meta, &compact).map_err(jsonrpc_internal)
        }
        Err(failure) => Ok(failure.render(MEMORY_SEARCH_TOOL, &meta)),
    }
}

#[derive(Serialize)] struct SearchSignalsData { margin: f64, lane_agreement: f64, dense_spread: f64, containment: bool }
#[derive(Serialize)] struct SearchAnswerData { text: String, confidence: String, citations: Vec<String>, signals: SearchSignalsData }
#[derive(Serialize)] struct SearchData {
    results: Vec<V2CompactMemory>,
    #[serde(skip_serializing_if = "Option::is_none")]
    answer: Option<SearchAnswerData>,
}
