//! The transcript recipe's entry point.

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::{EstateCoordinator, RerankDirective};
use locus_kit::filter::Filter;

use crate::error::{RecipeRunError, SubstrateError};
use crate::room_resolution::precise_matches;
use crate::shaped_recall::balanced_union_best_request;

use super::{TranscriptRecallOutput, TRANSCRIPT_POOL};

/// Execute the fixed transcript recipe. A strict lower-stage failure comes back as
/// a typed outcome. Callers must check `strict.available`. When it is false, return
/// the operation's unavailable response, and do not present first-stage order as
/// reranked output.
pub fn run(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    query: &str,
    filter: Filter,
    now: i64,
    node_names: &std::collections::HashMap<String, (String, String)>,
) -> Result<TranscriptRecallOutput, RecipeRunError> {
    let request = balanced_union_best_request(
        query, filter, TRANSCRIPT_POOL, None,
        Some(RerankDirective::strict_transcript(Some("transcript_strict"))),
        "memory_recall_transcript",
    );
    let result = coord.recall_scored(handle, request, now)
        .map_err(|e| SubstrateError::new("recall_transcript", format!("{e:?}")))?;
    let cross_encoder = result.cross_encoder.clone().ok_or_else(|| SubstrateError::new("recall_transcript", "strict rerank report missing"))?;
    let strict = cross_encoder.strict_transcript.clone().ok_or_else(|| SubstrateError::new("recall_transcript", "strict rerank evidence missing"))?;
    let matches = if strict.available { precise_matches(&result.hits, node_names) } else { Vec::new() };
    Ok(TranscriptRecallOutput { matches, cross_encoder, strict })
}
