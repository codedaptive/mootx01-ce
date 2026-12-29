use super::BM25MainPart;
use crate::engine::inverted_index::OrdinalPosting;
use crate::{BM25Weighting, TermFreqTable, BLOCK_SIZE};
use std::collections::{HashMap, HashSet};

impl BM25MainPart {
    pub(super) fn build(tf: &TermFreqTable, lengths: &HashMap<String, usize>) -> Self {
        let ids: HashSet<_> = lengths.keys().chain(tf.values().flat_map(HashMap::keys)).collect();
        let mut item_ids: Vec<_> = ids.into_iter().cloned().collect();
        item_ids.sort_unstable();
        let ordinals: HashMap<_, _> = item_ids.iter().enumerate()
            .map(|(i, id)| (id, u32::try_from(i).unwrap_or(u32::MAX))).collect();
        let mut main = Self {
            doc_lengths: item_ids.iter().map(|id| lengths.get(id)
                .map_or(-1, |&dl| i32::try_from(dl).unwrap_or(i32::MAX))).collect(),
            term_counts: vec![0; item_ids.len()],
            term_mapping: BM25Weighting::build_term_id_map(tf),
            num_docs: lengths.len(),
            total_length: lengths.values().sum(),
            ..Self::default()
        };
        main.postings.resize_with(tf.len(), Vec::new);
        for (term, docs) in tf {
            main.posting_count += docs.len();
            let list = &mut main.postings[main.term_mapping[term] as usize];
            for (id, &freq) in docs {
                let ordinal = ordinals[id];
                main.term_counts[ordinal as usize] += 1;
                list.push(OrdinalPosting { ordinal, impact: i32::try_from(freq).unwrap_or(i32::MAX) });
            }
            list.sort_unstable_by_key(|p| p.ordinal);
        }
        main.item_ids = item_ids;
        main.build_bounds();
        main
    }

    fn build_bounds(&mut self) {
        for list in &self.postings {
            let mut maxima = Vec::new();
            let mut minima = Vec::new();
            let mut ends = Vec::new();
            for block in list.chunks(BLOCK_SIZE) {
                maxima.push(block.iter().map(|p| p.impact).max().unwrap_or(0));
                minima.push(block.iter().map(|p| self.doc_lengths[p.ordinal as usize].max(0)).min().unwrap_or(0));
                ends.push(block[block.len() - 1].ordinal);
            }
            self.term_max_tf.push(maxima.iter().copied().max().unwrap_or(0));
            self.term_min_dl.push(minima.iter().copied().min().unwrap_or(0));
            self.block_max_tf.push(maxima);
            self.block_min_dl.push(minima);
            self.block_last_ordinals.push(ends);
        }
    }
}
