use super::BM25ResidentIndex;
use crate::engine::KeywordCorpusCounts;

impl BM25ResidentIndex {
    pub fn corpus_counts(&self) -> KeywordCorpusCounts {
        KeywordCorpusCounts {
            documents: i64::try_from(self.num_docs).unwrap_or(i64::MAX),
            total_length: i64::try_from(self.total_length).unwrap_or(i64::MAX),
            postings: i64::try_from(self.posting_count).unwrap_or(i64::MAX),
            distinct_terms: i64::try_from(self.distinct_term_count).unwrap_or(i64::MAX),
        }
    }
}
