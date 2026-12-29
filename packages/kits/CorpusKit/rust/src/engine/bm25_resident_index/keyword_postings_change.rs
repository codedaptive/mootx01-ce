use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeywordPostingsChange {
    pub item_id: String,
    pub term_frequencies: HashMap<String, usize>,
    pub length: usize,
    pub prior_terms: Option<Vec<String>>,
    pub(crate) counts_delta: Option<crate::engine::KeywordCorpusCounts>,
}

impl KeywordPostingsChange {
    pub fn new(item_id: String, term_frequencies: HashMap<String, usize>, length: usize,
        prior_terms: Option<Vec<String>>) -> Self {
        Self { item_id, term_frequencies, length, prior_terms, counts_delta: None }
    }
}
