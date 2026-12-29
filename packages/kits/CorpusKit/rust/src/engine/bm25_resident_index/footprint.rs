use super::BM25ResidentIndex;

const POSTING_BYTES: u64 = 12;
const TERM_BYTES: u64 = 128;
const DOCUMENT_BYTES: u64 = 96;

impl BM25ResidentIndex {
    pub fn footprint(postings: u64, distinct_terms: u64, documents: u64) -> u64 {
        postings.saturating_mul(POSTING_BYTES)
            .saturating_add(distinct_terms.saturating_mul(TERM_BYTES))
            .saturating_add(documents.saturating_mul(DOCUMENT_BYTES))
            .min(i64::MAX.unsigned_abs())
    }
}
