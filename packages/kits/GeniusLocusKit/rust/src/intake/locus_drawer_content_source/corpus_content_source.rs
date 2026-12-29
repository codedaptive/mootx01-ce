// intake/locus_drawer_content_source/corpus_content_source.rs — the
// `CorpusContentSource` impl: single and batched record reads, the empty change
// feed and the deterministic active-id order.

use corpus_kit::content::{
    CorpusContentChangeBatch, CorpusContentId, CorpusContentRecord, CorpusContentSource,
};
use corpus_kit::error::CorpusKitError;
use locus_kit::dataset_handle::DATASET_HANDLE_EMBEDDING_MODEL_ID;
use locus_kit::drawer_operational::ContentKind;

use super::LocusDrawerContentSource;

impl CorpusContentSource for LocusDrawerContentSource {
    fn record(&self, id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError> {
        let drawer = self
            .estate
            .drawer_by_id(id)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(drawer.as_ref().and_then(Self::content_record))
    }

    /// One indexed `IN` read per chunk of ids (`Estate::get_drawers`), never
    /// one drawer query per id: the room-topic cohort and the corpus encode
    /// resolve thousands of ids per call. Same records as `record` per id.
    /// For an attached engine, the wing-lexicon cohort builds its records from
    /// the rows it already read (`cohort_records`) and does not call this.
    fn records_for(
        &self,
        ids: &[&str],
    ) -> Result<std::collections::HashMap<String, CorpusContentRecord>, CorpusKitError> {
        let drawers = self
            .estate
            .get_drawers(ids)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(drawers
            .iter()
            .filter_map(Self::content_record)
            .map(|record| (record.id.clone(), record))
            .collect())
    }

    fn changes(
        &self,
        _cursor: Option<&str>,
        _limit: usize,
    ) -> Result<CorpusContentChangeBatch, CorpusKitError> {
        Ok(CorpusContentChangeBatch::empty())
    }

    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        // Collect (filed_at, content, id) tuples and sort on all three, never on
        // the drawer UUID alone. UUID order differs across fresh estates (each
        // run mints different random UUIDs), which changes the encounter order
        // in TermDocumentCounts, then the vocabulary indices, then the model
        // weights, and recall scores drift between replay runs. filed_at leads:
        // it is seed-derived when MOOT_BENCH_EPOCH_NOW is active. content breaks
        // filed_at ties: it is a pure function of the corpus. id breaks the
        // rows equal on both, so the order is the same on every run.
        let mut entries: Vec<(i64, String, String)> = Vec::new(); // (filed_at_ms, content, id)
        let mut cursor: Option<String> = None;
        let page_size = 2_000usize;
        loop {
            let page = self
                .estate
                .active_drawers_after(cursor.as_deref(), page_size)
                .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
            if page.is_empty() {
                break;
            }
            cursor = page.last().map(|d| d.id.clone());
            for drawer in &page {
                if !drawer.content.is_empty()
                    && drawer.content_kind() != ContentKind::Dataset
                    && drawer.embedding_model_id != DATASET_HANDLE_EMBEDDING_MODEL_ID
                {
                    entries.push((drawer.filed_at, drawer.content.clone(), drawer.id.clone()));
                }
            }
            if page.len() < page_size {
                break;
            }
        }
        // filed_at ascending, then content by UTF-8 bytes, then id compared
        // case-insensitively: ASCII lower case first, then the stored bytes, so
        // two spellings of one id still have a fixed order. A store can hold both
        // upper- and lower-case spellings of an id, so folding case keeps their
        // order fixed. This is the fold LocusKit's room read applies
        // (`room_read_id_cmp`, crate-private there). The id compare folds byte by
        // byte, so no string is built.
        entries.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| a.1.as_bytes().cmp(b.1.as_bytes()))
                .then_with(|| {
                    a.2.bytes()
                        .map(|c| c.to_ascii_lowercase())
                        .cmp(b.2.bytes().map(|c| c.to_ascii_lowercase()))
                })
                .then_with(|| a.2.as_bytes().cmp(b.2.as_bytes()))
        });
        Ok(entries.into_iter().map(|(_, _, id)| id).collect())
    }

    fn active_content_ids_limited(
        &self,
        limit: usize,
    ) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        self.estate
            .active_corpus_content_ids_limited(limit)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))
    }
}
