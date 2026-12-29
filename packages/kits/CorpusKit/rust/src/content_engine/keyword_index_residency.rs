use super::CorpusContentEngine;
use crate::KeywordIndexResidency;

impl CorpusContentEngine {
    pub fn keyword_index_residency(&self) -> KeywordIndexResidency {
        self.inverted_index.residency()
    }
}
