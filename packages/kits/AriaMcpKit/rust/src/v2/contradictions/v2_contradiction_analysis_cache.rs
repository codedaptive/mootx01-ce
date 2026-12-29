use std::collections::BTreeMap;

use super::stored_analysis::StoredAnalysis;

/// A server-local cache for hunt results. It holds only selection metadata and
/// digests, never memory bodies or snippets.
#[derive(Debug, Default)]
pub struct V2ContradictionAnalysisCache {
    pub(super) analyses: BTreeMap<String, StoredAnalysis>,
    pub(super) retained_bytes: usize,
}
