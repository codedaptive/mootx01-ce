//! `WingLexiconExpansion::expand`: appends a query's best-scoring PPMI
//! neighbour terms within a term and byte budget.

use std::collections::{BTreeMap, BTreeSet};
use substrate_ml::ppmi::PPMINeighbour;
use corpus_kit::tokenizer::default_keyword_tokens;

use super::wing_expanded_query::WingExpandedQuery;

pub struct WingLexiconExpansion;
impl WingLexiconExpansion {
    pub fn expand(query: &str, neighbours: &BTreeMap<String, Vec<PPMINeighbour>>,
                  generation: Option<&str>, max_terms: usize, max_utf8_bytes: usize) -> WingExpandedQuery {
        let unchanged = || WingExpandedQuery { text: query.to_string(), added_terms: vec![], generation: None };
        if max_terms == 0 || max_utf8_bytes <= query.len() || generation.is_none() { return unchanged(); }
        let seeds = default_keyword_tokens(query);
        let existing: BTreeSet<String> = seeds.iter().cloned().collect();
        let mut best: BTreeMap<String, f64> = BTreeMap::new();
        for seed in &existing {
            for neighbour in neighbours.get(seed).into_iter().flatten() {
                if !neighbour.score.is_finite() || neighbour.score <= 0.0 || existing.contains(&neighbour.term_id) { continue; }
                if default_keyword_tokens(&neighbour.term_id) != vec![neighbour.term_id.clone()] { continue; }
                let entry = best.entry(neighbour.term_id.clone()).or_default();
                *entry = (*entry).max(neighbour.score);
            }
        }
        let mut ranked: Vec<_> = best.into_iter().collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let mut text = query.to_string();
        let mut added_terms = vec![];
        for (term, _) in ranked {
            if added_terms.len() >= max_terms.min(32) { break; }
            let separator = if text.is_empty() { "" } else { " " };
            if text.len() + separator.len() + term.len() > max_utf8_bytes { continue; }
            text.push_str(separator); text.push_str(&term); added_terms.push(term);
        }
        WingExpandedQuery { text, generation: if added_terms.is_empty() { None } else { generation.map(str::to_string) }, added_terms }
    }
}
