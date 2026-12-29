//! Setup for the recipe span-hit tests: the clocks and query, the lexical provider, the query encoder, the published span rows and the target-span check.
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use engram_lib::Engram;
use genius_locus_kit::span_rerank::{
    SpanRerankEncoding, SpanRerankError, SpanRerankHit, SpanRerankVector, SpanVectorReading,
    SynapseSpanVectorReader,
};
use synapsekit::{EmbeddingProvider, SynapseKitError};

mod fixture;

pub(super) use fixture::Fixture;

pub(super) const NOW: i64 = 1_700_000_000_000; // 2023-11-14 UTC, epoch milliseconds.
pub(super) const OLD: i64 = NOW - 40 * 86_400_000;
pub(super) const MODEL: &str = "recipe-span-fixture-v1";
pub(super) const QUERY: &str = "reactor";

/// Empty floats explicitly opt out of dense retrieval. Binary retrieval has
/// no registered coordinator vector store. The separate span stage still runs.
pub(super) struct LexicalProvider;
impl EmbeddingProvider for LexicalProvider {
    fn model_id(&self) -> &str { "recipe-lexical-v1" }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, _: &str) -> Result<Engram, SynapseKitError> { Ok(Engram::ZERO) }
    fn embed_float(&self, _: &str) -> Result<Vec<f32>, SynapseKitError> { Ok(Vec::new()) }
}

pub(super) struct QueryAxis;
impl SpanRerankEncoding for QueryAxis {
    fn model_id(&self) -> &str { MODEL }
    fn encode_query(&self, _: &str) -> Result<Vec<f32>, SpanRerankError> {
        Ok(vec![1.0, 0.0, 0.0, 0.0])
    }
}

/// A deterministic publication boundary for the dated-fill case: the pool's
/// first row read sees no target vectors; the dated read sees the persisted
/// vectors. It decorates the real Synapse reader, not a recipe/RecallHit fake,
/// and neither manufactures a SpanRerankHit nor relies on elapsed time.
pub(super) struct PublishedRows {
    pub(super) reader: SynapseSpanVectorReader,
    pub(super) defer_id: Option<String>,
    pub(super) reads: AtomicUsize,
}
impl SpanVectorReading for PublishedRows {
    fn span_vectors(&self, ids: &[String], model: &str)
        -> Result<HashMap<String, Vec<SpanRerankVector>>, SpanRerankError>
    {
        let call = self.reads.fetch_add(1, Ordering::SeqCst);
        let mut rows = self.reader.span_vectors(ids, model)?;
        if call == 0 {
            if let Some(id) = &self.defer_id { rows.remove(id); }
        }
        Ok(rows)
    }
}

pub(super) fn assert_target_span(actual: &Option<SpanRerankHit>, id: &str, lexical_rank: usize) {
    assert_eq!(actual, &Some(SpanRerankHit {
        item_id: id.into(), best_span_index: 2, best_span_start: 2, best_span_end: 5,
        cosine: 0.5, bm25_rank: lexical_rank, content_version: "fixture-content-v1".into(),
    }), "the recipe keeps the selected source span, not another row's evidence");
}
