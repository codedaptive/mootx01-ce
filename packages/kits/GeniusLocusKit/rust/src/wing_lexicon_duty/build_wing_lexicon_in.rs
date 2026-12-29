use super::wing_lexicon_eligible_in;
use crate::EstateCoordinator;
use corpus_kit::CorpusContentEngine;
use corpus_kit_providers::wing_lexicon_store::{WingLexiconBuildReport, WingLexiconDocument, WingLexiconError, WingLexiconStore};
use locus_kit::estate::Estate;

pub(crate) fn build_wing_lexicon_in(estate: &Estate, corpus: &CorpusContentEngine, wing_id: &str,
    cohort: &[WingLexiconDocument], membership: &[(String, i64)], now_secs: i64, max_documents: usize)
    -> Result<WingLexiconBuildReport, WingLexiconError> {
    let (storage, _, _) = corpus.scoped_lsa_resources();
    let revision = EstateCoordinator::wing_lexicon_revision(cohort, wing_id);
    WingLexiconStore::new(storage).rebuild(wing_id, &revision, cohort, now_secs, max_documents, || {
        let current = wing_lexicon_eligible_in(estate, wing_id, max_documents)
            .map_err(|e| WingLexiconError::Storage(e.to_string()))?;
        Ok(EstateCoordinator::wing_lexicon_membership(&current) == membership)
    })
}
