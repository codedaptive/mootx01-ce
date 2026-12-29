// external_corpus.rs: an external corpus and its hybrid recall through CorpusKit.

use corpus_kit::{CorpusContentEngine, CorpusContentHit, CorpusKitResult};

use super::ExternalEntry;

/// An external corpus for benchmark comparison.
#[derive(Debug, Clone)]
pub struct ExternalCorpus {
    /// Human-readable corpus name.
    pub name: String,
    /// The reference entries.
    pub entries: Vec<ExternalEntry>,
}

impl ExternalCorpus {
    pub fn new(name: impl Into<String>, entries: Vec<ExternalEntry>) -> Self {
        ExternalCorpus {
            name: name.into(),
            entries,
        }
    }

    /// Execute hybrid BM25+vector recall for each corpus entry via the
    /// supplied canonical-content engine. Returns one `Vec<CorpusContentHit>`
    /// per entry, in entry order. Entries with empty content return an empty vec.
    ///
    /// - `corpus`: the estate's `CorpusContentEngine`.
    /// - `limit`: maximum canonical content hits per entry.
    /// - `now_millis`: Unix epoch milliseconds for deterministic time.
    pub fn hybrid_recall(
        &self,
        corpus: &CorpusContentEngine,
        limit: usize,
        _now_millis: i64,
    ) -> CorpusKitResult<Vec<Vec<CorpusContentHit>>> {
        let mut results: Vec<Vec<CorpusContentHit>> = Vec::with_capacity(self.entries.len());
        for entry in &self.entries {
            if entry.content.trim().is_empty() {
                results.push(Vec::new());
                continue;
            }
            let hits = corpus.recall(&entry.content, limit)?;
            results.push(hits);
        }
        Ok(results)
    }
}
