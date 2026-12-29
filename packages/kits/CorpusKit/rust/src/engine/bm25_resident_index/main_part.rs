use crate::engine::inverted_index::OrdinalPosting;
use std::collections::HashMap;

#[derive(Default)]
pub(crate) struct BM25MainPart {
    pub(super) item_ids: Vec<String>,
    pub(super) doc_lengths: Vec<i32>,
    pub(super) term_counts: Vec<usize>,
    pub(super) term_mapping: HashMap<String, u32>,
    pub(super) postings: Vec<Vec<OrdinalPosting>>,
    pub(super) block_max_tf: Vec<Vec<i32>>,
    pub(super) block_min_dl: Vec<Vec<i32>>,
    pub(super) block_last_ordinals: Vec<Vec<u32>>,
    pub(super) term_max_tf: Vec<i32>,
    pub(super) term_min_dl: Vec<i32>,
    pub(super) posting_count: usize,
    pub(super) num_docs: usize,
    pub(super) total_length: usize,
}
