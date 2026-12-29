//! `EstateCoordinator::reindex_keywords`: Rebuild every indexed drawer's BM25 document (verbatim
//! text plus the ssc_facts supplement) and nothing else: the keyword-only reindex the `mootx01
//! reindex --lane keyword` command runs (GENIUSLOCUSKIT_SPEC § Keyword-only reindex).

use super::*;

impl EstateCoordinator {
    /// Rebuild every indexed drawer's BM25 document (verbatim text plus the
    /// ssc_facts supplement) and nothing else: the keyword-only reindex the
    /// `mootx01 reindex --lane keyword` command runs (GENIUSLOCUSKIT_SPEC
    /// § Keyword-only reindex). No drawer is re-imported and no vector is
    /// re-encoded; idempotent. Returns `None` when no corpus is registered for
    /// the estate (a locus-only estate has no keyword index).
    pub fn reindex_keywords(
        &self,
        handle: &EstateHandle,
    ) -> Result<Option<corpus_kit::KeywordReindexReport>, VerbDispatchError> {
        self.estate_for_verb(handle)?;
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        let Some(corpus) = self.corpus_kits.get(handle) else {
            return Ok(None);
        };
        corpus.reindex_keywords().map(Some).map_err(|e| {
            VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "reindexKeywords".to_string(),
                reason: e.to_string(),
            })
        })
    }
}
