use super::BM25MainPart;
use crate::engine::inverted_index::{BM25TermScorer, PostingCursor};
use crate::{Algorithm, BM25Parameters, BM25Weighting, InvertedIndex, QUANT_SCALE};
use std::collections::HashMap;

impl BM25MainPart {
    pub(super) fn top_k(
        &self, terms: &[(&str, f64)], avgdl: f64, parameters: BM25Parameters,
        k: usize, algorithm: Option<Algorithm>, admitted: impl Fn(u32) -> bool,
    ) -> Vec<(u32, i64)> {
        let lists = terms.iter().filter_map(|&(term, idf)| {
            let id = *self.term_mapping.get(term)? as usize;
            Some((id, BM25TermScorer {
                idf, avgdl, parameters, lengths: &self.doc_lengths,
                block_min_dl: &self.block_min_dl[id],
            }))
        });
        let mut cursors = Vec::new();
        let mut prune = algorithm.filter(|_| BM25Weighting::bounds_are_exact(parameters));
        for (id, scorer) in lists {
            let bound = scorer.bound(self.term_max_tf[id], self.term_min_dl[id]);
            if scorer.idf < 0.0 || bound > i32::MAX / QUANT_SCALE { prune = None; }
            let mut cursor = PostingCursor::new(
                id as u32, bound.saturating_mul(QUANT_SCALE), QUANT_SCALE,
                &self.postings[id], &self.block_max_tf[id], &self.block_last_ordinals[id],
            );
            cursor.scorer = Some(scorer);
            cursors.push(cursor);
        }
        let population = self.item_ids.len();
        match prune {
            Some(Algorithm::Wand) => InvertedIndex::run_wand(population, &mut cursors, k, admitted),
            Some(Algorithm::BlockMaxWand) => InvertedIndex::run_bmw(population, &mut cursors, k, admitted),
            None => Self::scan(cursors, k, admitted),
        }
    }

    fn scan(cursors: Vec<PostingCursor<'_>>, k: usize, admitted: impl Fn(u32) -> bool) -> Vec<(u32, i64)> {
        let mut scores = HashMap::<u32, i64>::new();
        for mut cursor in cursors {
            while let Some(o) = cursor.current_ordinal() {
                if admitted(o) {
                    *scores.entry(o).or_default() += i64::from(cursor.current_impact()) * i64::from(QUANT_SCALE);
                }
                cursor.advance();
            }
        }
        let mut ranked: Vec<_> = scores.into_iter().collect();
        ranked.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        ranked.truncate(k);
        ranked
    }
}
