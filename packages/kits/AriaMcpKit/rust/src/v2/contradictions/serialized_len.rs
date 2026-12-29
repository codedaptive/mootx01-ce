use serde::Serialize;

use super::v2_contradiction_analysis_binding::V2ContradictionAnalysisBinding;
use super::v2_contradiction_cache_error::V2ContradictionCacheError;
use super::v2_contradiction_candidate::V2ContradictionCandidate;

const RETAINED_ANALYSIS_ACCOUNTING_SLACK_BYTES: usize = 64;

pub(super) fn serialized_len(
    analysis_ref: &str,
    binding: &V2ContradictionAnalysisBinding,
    created_at_ms: i64,
    expires_at_ms: i64,
    candidates: &[V2ContradictionCandidate],
) -> Result<usize, V2ContradictionCacheError> {
    #[derive(Serialize)]
    struct RetainedBinding<'a> {
        estate_id: String,
        authorization_context: &'a str,
        analysis_revision: &'a str,
    }
    #[derive(Serialize)]
    struct Retained<'a> {
        analysis_ref: &'a str,
        binding: RetainedBinding<'a>,
        created_at_ms: i64,
        last_accessed_at_ms: i64,
        expires_at_ms: i64,
        candidates: &'a [V2ContradictionCandidate],
    }
    serde_json::to_vec(&Retained {
        analysis_ref,
        binding: RetainedBinding {
            estate_id: binding.estate_id.hyphenated().to_string(),
            authorization_context: &binding.authorization_context,
            analysis_revision: &binding.analysis_revision,
        },
        created_at_ms,
        last_accessed_at_ms: created_at_ms,
        expires_at_ms,
        candidates,
    })
    .map(|value| value.len())
    // Last-access time changes after retention. This fixed upper bound covers
    // both signed i64 encodings, keeping the 16 MiB limit conservative without
    // retaining a second serialized copy on every read.
    .and_then(|bytes| {
        bytes
            .checked_add(RETAINED_ANALYSIS_ACCOUNTING_SLACK_BYTES)
            .ok_or(serde_json::Error::io(std::io::Error::other("retained-state size overflow")))
    })
    .map_err(|_| V2ContradictionCacheError::RetainedStateEncodingFailed)
}
