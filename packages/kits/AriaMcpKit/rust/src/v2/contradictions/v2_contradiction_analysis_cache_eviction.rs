//! Eviction: expiry, per-context and server-wide capacity, and LRU removal.

use super::cache_limits::{MAX_LIVE_ANALYSES_PER_CONTEXT, MAX_LIVE_ANALYSES_SERVER_WIDE};
use super::stored_analysis::StoredAnalysis;
use super::v2_contradiction_analysis_cache::V2ContradictionAnalysisCache;

impl V2ContradictionAnalysisCache {
    pub(super) fn evict_expired(&mut self, now_ms: i64) {
        let expired: Vec<String> = self
            .analyses
            .iter()
            .filter_map(|(reference, stored)| (now_ms >= stored.expires_at_ms).then(|| reference.clone()))
            .collect();
        for reference in expired {
            self.remove(&reference);
        }
    }

    pub(super) fn evict_to_context_capacity(&mut self, context: &str, now_ms: i64) {
        self.evict_expired(now_ms);
        while self
            .analyses
            .values()
            .filter(|stored| stored.binding.authorization_context == context)
            .count()
            >= MAX_LIVE_ANALYSES_PER_CONTEXT
        {
            if !self.evict_lru(Some(context)) {
                break;
            }
        }
    }

    pub(super) fn evict_to_server_capacity(&mut self, now_ms: i64) {
        self.evict_expired(now_ms);
        while self.analyses.len() >= MAX_LIVE_ANALYSES_SERVER_WIDE {
            if !self.evict_lru(None) {
                break;
            }
        }
    }

    pub(super) fn evict_lru(&mut self, context: Option<&str>) -> bool {
        let reference = self
            .analyses
            .iter()
            .filter(|(_, stored)| {
                context
                    .map(|context| stored.binding.authorization_context == context)
                    .unwrap_or(true)
            })
            .min_by(|(left_reference, left), (right_reference, right)| {
                left.last_accessed_at_ms
                    .cmp(&right.last_accessed_at_ms)
                    .then_with(|| left.created_at_ms.cmp(&right.created_at_ms))
                    .then_with(|| left_reference.cmp(right_reference))
            })
            .map(|(reference, _)| reference.clone());
        reference.map(|reference| self.remove(&reference)).is_some()
    }

    fn remove(&mut self, reference: &str) -> Option<StoredAnalysis> {
        let removed = self.analyses.remove(reference)?;
        self.retained_bytes = self.retained_bytes.saturating_sub(removed.retained_bytes);
        Some(removed)
    }
}
