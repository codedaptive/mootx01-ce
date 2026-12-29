#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeywordCorpusCounts {
    pub documents: i64,
    pub total_length: i64,
    pub postings: i64,
    pub distinct_terms: i64,
}

impl KeywordCorpusCounts {
    pub const ZERO: Self = Self { documents: 0, total_length: 0, postings: 0, distinct_terms: 0 };

    pub fn add(&mut self, delta: Self) {
        self.documents += delta.documents;
        self.total_length += delta.total_length;
        self.postings += delta.postings;
        self.distinct_terms += delta.distinct_terms;
    }
}
