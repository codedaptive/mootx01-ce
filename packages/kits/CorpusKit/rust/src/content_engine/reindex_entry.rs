// reindex_entry.rs: `CorpusContentEngine` the reindex entry points: `reindex`, `reindex_keywords`, `reindex_with_budget`, `reindex_with_budget_reporting`.

use super::*;

impl CorpusContentEngine {
    /// Retrain every trainable slot from scratch and re-index every active
    /// content row without a serving gap.
    ///
    /// The operation is a shadow swap: trainable slots (RandomIndexing and
    /// LSA — identified by having a `fresh_basis_blob`) write new vectors
    /// into a shadow generation that is invisible to queries until the atomic
    /// publish at the end. The serving generation remains readable throughout
    /// the build. Training keeps each new basis row back from storage; the
    /// publish flips the serving generation and writes those basis rows in one
    /// transaction, so a reindex never persists a basis apart from its
    /// generation, then the HNSW graph is rebuilt from the new serving rows.
    ///
    /// Before anything else the call finds the building shadows this job owns
    /// (SPEC B-30): the trainable slot models whose registry row is `building`.
    /// The find runs first, before any budget, cohort or cancellation check, so
    /// every exit can end the shadows it owns. Each owned model is resumed rather
    /// than begun again: its shadow generation G is kept, its rows are emptied,
    /// and the re-embed writes into G before the publish. An owned shadow that the
    /// pass does not publish is abandoned on every exit, a budget skip and a
    /// cancellation included. A building shadow of a model that no trainable slot
    /// owns is never read or changed. One pass runs at a time on an engine: the
    /// call waits while another reindex pass or young-basis settle runs.
    ///
    /// On failure mid-way (any error after a begin or a resume and before the
    /// publish commits, a publish refused because the shadow is no longer
    /// building included), `abandon_shadow_generation` is called
    /// to delete shadow vector and graph rows and retain the shadow number in the registry
    /// with `shadow_state = 'abandoned'`, and each trainable slot's serving basis
    /// is restored in memory. The original error is always returned — returning
    /// the abandon error in its place would hide the real cause. The old serving
    /// generation and its persisted basis remain intact and keep serving.
    pub fn reindex(&self, now_millis: i64) -> CorpusKitResult<()> {
        let _pass = self.lock_reindex_pass();
        let owned = self.owned_building_shadows()?;
        let outcome = self.reindex_impl(now_millis, None, None, None, &owned, None, None, &[]);
        self.settle_owned_shadows(&owned, outcome).map(|_| ())
    }

    /// Rebuild every indexed record's BM25 document, and nothing else: the
    /// keyword-only reindex (CORPUSKIT_INTERFACE § Keyword-only reindex). For
    /// each content ID with a live index checkpoint it reads the current
    /// source record and re-tokenises `lexical_index_text` (verbatim text plus
    /// the ssc_facts supplement) into the inverted index, one write batch per
    /// `WRITE_TRANSACTION_RECORDS` records. No embedding runs and no vector,
    /// coverage or index-state row is touched, so it repairs an estate whose
    /// keyword documents were composed without the supplement without
    /// re-importing or re-encoding anything. Idempotent: `index` replaces an
    /// item's postings, so a second pass writes the same documents. A
    /// checkpointed ID the source no longer answers is counted in `missing`
    /// and left as it is (removal belongs to the indexing paths).
    pub fn reindex_keywords(&self) -> CorpusKitResult<KeywordReindexReport> {
        if !matches!(self.configuration.index_unit(), CorpusIndexUnitPolicy::WholeContent) {
            return Err(CorpusKitError::InvalidConfiguration(
                "keyword-only reindex requires the whole-content index unit".into(),
            ));
        }
        let ids = self.indexed_content_ids()?;
        let mut report = KeywordReindexReport::default();
        for chunk in ids.chunks(WRITE_TRANSACTION_RECORDS) {
            let refs: Vec<&str> = chunk.iter().map(String::as_str).collect();
            let records = self.source.records_for(&refs)?;
            let documents: Vec<(&str, Vec<String>)> = chunk
                .iter()
                .filter_map(|id| records.get(id))
                .map(|record| (record.id.as_str(), default_keyword_tokens(&lexical_index_text(record))))
                .collect();
            let inverted_index = &self.inverted_index;
            let mut changes = Vec::with_capacity(documents.len());
            inverted_index.begin_writes();
            self.storage
                .transaction(persistence_kit::IsolationLevel::Serializable, &mut |txn| {
                    changes.clear();
                    let rows = txn.row_store();
                    for (id, tokens) in &documents {
                        changes.push(inverted_index.index_into(id, tokens, rows.as_ref())?);
                    }
                    Ok(())
                })
                .inspect_err(|_| inverted_index.abandon_writes())
                .map_err(|error| CorpusKitError::StoreUnavailable(format!("{error:?}")))?;
            inverted_index.commit_writes(&changes);
            report.missing += chunk.len() - documents.len();
            report.reindexed += documents.len();
        }
        Ok(report)
    }

    pub fn reindex_with_budget(
        &self,
        now_millis: i64,
        budget: &RetrainingBudget,
    ) -> CorpusKitResult<crate::CorpusRetrainingReport> {
        self.reindex_with_budget_reporting(now_millis, budget, &|_| {})
    }

    /// `reindex_with_budget` with a progress callback: called once when
    /// training starts, once per re-embed batch, and once before publish
    /// (`CorpusRetrainingProgress`). The callback runs on the retraining
    /// thread; keep it cheap.
    ///
    /// The owned building shadows are found first and settled on every exit
    /// (SPEC B-30). Like `reindex`, the call waits while another pass runs. A budget skip, a cancellation and an error each end the
    /// shadows this pass did not publish. A model the report lists as completed
    /// is never abandoned, because it was published.
    ///
    /// The pass's own report or error is returned unchanged, except where an
    /// abandon fails under a report. A report over a shadow that is still building
    /// would hide it, so two places return that abandon's failure as
    /// `StoreUnavailable` in place of the skip report:
    /// - `settle_owned_shadows`, for the owned shadows an `Ok` report did not
    ///   publish (a document-limit skip, a cancellation, a budget stop before the
    ///   span began);
    /// - `reindex_impl`, for the shadows it began or resumed when the budget stops
    ///   training inside the span.
    ///
    /// On an error exit it is the other way round: the original error is returned
    /// and every abandon failure is discarded, both the span guard's and the
    /// settle's retry of the owned shadows.
    pub fn reindex_with_budget_reporting(
        &self,
        now_millis: i64,
        budget: &RetrainingBudget,
        progress: &dyn Fn(&crate::CorpusRetrainingProgress),
    ) -> CorpusKitResult<crate::CorpusRetrainingReport> {
        let _pass = self.lock_reindex_pass();
        let owned = self.owned_building_shadows()?;
        let outcome = self.budgeted_reindex(now_millis, budget, progress, &owned);
        self.settle_owned_shadows(&owned, outcome)
    }
}
