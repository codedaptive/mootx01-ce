// chunk_for_estate.rs: `Corpus::chunk_for_estate`, splits and stamps one source's chunks.

use super::*;

impl Corpus {
    pub(super) fn chunk_for_estate(&self, text: &str, source_id: &str, now: i64) -> CorpusKitResult<Vec<Chunk>> {
        let frontier = CorpusErasureStore::new(Arc::clone(&self.storage)).erasure_stamp(source_id)?;
        // A fact recorded after open floors this allocation as well as naming its identity.
        if let Some(frontier) = frontier { self.estate_clocks.raise_chunks(frontier)?; }
        let mut chunks = split_chunks_with_frontier(text, source_id, ChunkerConfiguration::default(), frontier);
        #[cfg(test)]
        crate::corpus_ingest_queue::fire_ingest_attempt_hook(source_id)?;
        self.estate_clocks.stamp_chunks(&mut chunks, now)?;
        Ok(chunks)
    }
}
