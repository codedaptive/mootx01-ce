//! Retaining a hunt result in the cache.

use std::collections::BTreeSet;

use uuid::Uuid;

use super::cache_limits::{ANALYSIS_REFERENCE_TTL_MS, MAX_ANALYSIS_RETAINED_BYTES, MAX_CANDIDATES_PER_ANALYSIS};
use super::serialized_len::serialized_len;
use super::stored_analysis::StoredAnalysis;
use super::v2_contradiction_analysis_binding::V2ContradictionAnalysisBinding;
use super::v2_contradiction_analysis_cache::V2ContradictionAnalysisCache;
use super::v2_contradiction_cache_error::V2ContradictionCacheError;
use super::v2_contradiction_candidate::V2ContradictionCandidate;
use super::v2_contradiction_finding::V2ContradictionFinding;
use super::v2_contradiction_hunt_result::V2ContradictionHuntResult;

impl V2ContradictionAnalysisCache {
    /// Retain a read-only tiered-search result. The caller supplies opaque
    /// identities so tests and transports can use their own secure generator.
    pub fn store_hunt(
        &mut self,
        analysis_ref: String,
        candidate_ids: Vec<String>,
        binding: V2ContradictionAnalysisBinding,
        findings: Vec<V2ContradictionFinding>,
        now_ms: i64,
    ) -> Result<V2ContradictionHuntResult, V2ContradictionCacheError> {
        self.evict_expired(now_ms);
        if analysis_ref.is_empty() {
            return Err(V2ContradictionCacheError::InvalidAnalysisReference);
        }
        if self.analyses.contains_key(&analysis_ref) {
            return Err(V2ContradictionCacheError::DuplicateAnalysisReference);
        }
        if findings.len() > MAX_CANDIDATES_PER_ANALYSIS {
            return Err(V2ContradictionCacheError::CandidateLimitExceeded);
        }
        if candidate_ids.len() != findings.len() {
            return Err(V2ContradictionCacheError::CandidateIdentityCountMismatch);
        }
        let mut seen_ids = BTreeSet::new();
        let mut candidates = Vec::with_capacity(findings.len());
        for (candidate_id, finding) in candidate_ids.into_iter().zip(findings) {
            if candidate_id.is_empty() || !seen_ids.insert(candidate_id.clone()) {
                return Err(V2ContradictionCacheError::DuplicateCandidateIdentity);
            }
            if finding.tier == 0 || finding.tier > 3 {
                return Err(V2ContradictionCacheError::InvalidCandidateTier);
            }
            let source_id = Uuid::parse_str(&finding.source_memory_id).ok();
            let target_id = Uuid::parse_str(&finding.target_memory_id).ok();
            if !matches!(
                (source_id, target_id),
                (Some(source), Some(target))
                    if source.hyphenated().to_string() == finding.source_memory_id
                        && target.hyphenated().to_string() == finding.target_memory_id
                        && source.as_bytes() < target.as_bytes()
            ) {
                return Err(V2ContradictionCacheError::NonCanonicalCandidatePair);
            }
            if finding.rule_or_cue_version.is_empty()
                || finding.renewal_identity.is_empty()
                || finding.source_digest.is_empty()
                || finding.evidence_digest.is_empty()
            {
                return Err(V2ContradictionCacheError::IncompleteCandidateEvidence);
            }
            candidates.push(V2ContradictionCandidate::from_finding(candidate_id, finding));
        }

        let expires_at_ms = now_ms.saturating_add(ANALYSIS_REFERENCE_TTL_MS);
        let retained_bytes = serialized_len(
            &analysis_ref,
            &binding,
            now_ms,
            expires_at_ms,
            &candidates,
        )?;
        if retained_bytes > MAX_ANALYSIS_RETAINED_BYTES {
            return Err(V2ContradictionCacheError::RetainedStateLimitExceeded);
        }

        self.evict_to_context_capacity(&binding.authorization_context, now_ms);
        self.evict_to_server_capacity(now_ms);
        while self.retained_bytes.saturating_add(retained_bytes) > MAX_ANALYSIS_RETAINED_BYTES {
            if !self.evict_lru(None) {
                return Err(V2ContradictionCacheError::RetainedStateLimitExceeded);
            }
        }
        self.analyses.insert(
            analysis_ref.clone(),
            StoredAnalysis {
                binding,
                created_at_ms: now_ms,
                expires_at_ms,
                last_accessed_at_ms: now_ms,
                candidates: candidates.clone(),
                retained_bytes,
            },
        );
        self.retained_bytes += retained_bytes;
        Ok(V2ContradictionHuntResult {
            analysis_ref,
            expires_at_ms,
            candidates,
        })
    }
}
