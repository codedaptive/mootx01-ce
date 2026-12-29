// index_build.rs: `InvertedIndex::new`, building the ordinal-numbered posting lists and their block arrays.

use std::collections::HashMap;

use super::item_ordinal::{ItemOrdinal, OrdinalPosting};
use super::{InvertedIndex, BLOCK_SIZE};
use crate::engine::sparse_types::ImpactPosting;

impl InvertedIndex {
    /// Build an inverted index from pre-computed impact postings.
    ///
    /// Postings need NOT be pre-sorted; this constructor numbers every item by
    /// item_id ascending and orders each list by that ordinal.
    pub fn new(postings: HashMap<u32, Vec<ImpactPosting>>, num_docs: usize) -> Self {
        // Dense ordinals in item_id order: ordinal order IS item_id order, the
        // WAND pivoting invariant and the item_id tie-break.
        let mut item_ids: Vec<String> = postings.values().flatten().map(|p| p.item_id.clone()).collect();
        item_ids.sort_unstable();
        item_ids.dedup();
        // The BMW skip target is a block's last ordinal + 1, so the largest
        // ordinal must stay below u32::MAX.
        assert!(item_ids.len() < u32::MAX as usize, "InvertedIndex holds at most u32::MAX - 1 items");
        let ordinal_of: HashMap<&str, ItemOrdinal> =
            item_ids.iter().enumerate().map(|(n, id)| (id.as_str(), n as ItemOrdinal)).collect();

        let mut sorted: HashMap<u32, Vec<OrdinalPosting>> = HashMap::with_capacity(postings.len());
        let mut max_impact: HashMap<u32, i32> = HashMap::with_capacity(postings.len());
        for (term, posts) in &postings {
            let mut list: Vec<OrdinalPosting> = posts
                .iter()
                .map(|p| OrdinalPosting { ordinal: ordinal_of[p.item_id.as_str()], impact: p.impact })
                .collect();
            list.sort_by_key(|p| p.ordinal);
            let mx = list.iter().map(|p| p.impact).max().unwrap_or(0);
            max_impact.insert(*term, mx);
            sorted.insert(*term, list);
        }

        let block_max_impacts = Self::build_block_max_impacts(&sorted);
        let block_last_ordinals = Self::build_block_last_ordinals(&sorted);

        InvertedIndex {
            item_ids,
            sorted_postings: sorted,
            global_max_impact: max_impact,
            block_max_impacts,
            block_last_ordinals,
            num_docs,
        }
    }

    fn build_block_max_impacts(sorted: &HashMap<u32, Vec<OrdinalPosting>>) -> HashMap<u32, Vec<i32>> {
        let mut result = HashMap::with_capacity(sorted.len());
        for (term, posts) in sorted {
            let mut blocks = Vec::new();
            let mut i = 0;
            while i < posts.len() {
                let end = (i + BLOCK_SIZE).min(posts.len());
                let bm = posts[i..end].iter().map(|p| p.impact).max().unwrap_or(0);
                blocks.push(bm);
                i = end;
            }
            result.insert(*term, blocks);
        }
        result
    }

    fn build_block_last_ordinals(sorted: &HashMap<u32, Vec<OrdinalPosting>>) -> HashMap<u32, Vec<ItemOrdinal>> {
        let mut result = HashMap::with_capacity(sorted.len());
        for (term, posts) in sorted {
            let mut lasts = Vec::new();
            let mut i = 0;
            while i < posts.len() {
                let end = (i + BLOCK_SIZE).min(posts.len());
                lasts.push(posts[end - 1].ordinal);
                i = end;
            }
            result.insert(*term, lasts);
        }
        result
    }
}
