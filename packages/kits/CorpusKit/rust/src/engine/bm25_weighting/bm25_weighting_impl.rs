// bm25_weighting_impl.rs: `impl BM25Weighting`, the index build, the term-id map and the query pairs.

use super::{BM25Parameters, BM25Weighting, TermFreqTable};
use crate::engine::inverted_index::{InvertedIndex, QUANT_SCALE};
use crate::engine::sparse_types::ImpactPosting;
use std::collections::HashMap;

impl BM25Weighting {
    /// Build an `InvertedIndex` from BM25-weighted impacts.
    ///
    /// Returns the built index and the term→u32 mapping used.
    pub fn build(
        term_freqs: &TermFreqTable,
        doc_lengths: &HashMap<String, usize>,
        parameters: BM25Parameters,
    ) -> (InvertedIndex, HashMap<String, u32>) {
        let num_docs = doc_lengths.len();
        if num_docs == 0 {
            return (InvertedIndex::new(HashMap::new(), 0), HashMap::new());
        }

        // avgdl
        let total_len: usize = doc_lengths.values().sum();
        let avgdl = total_len as f64 / num_docs as f64;

        // Stable term→u32 mapping (sorted alphabetically for reproducibility).
        let term_mapping = Self::build_term_id_map(term_freqs);

        // Compute per-posting quantized impacts.
        let mut postings: HashMap<u32, Vec<ImpactPosting>> = HashMap::new();
        for (term, doc_tfs) in term_freqs {
            let Some(&term_id) = term_mapping.get(term) else { continue };
            let idf = Self::idf(num_docs, doc_tfs.len());

            let mut term_postings = Vec::with_capacity(doc_tfs.len());
            for (item_id, &tf) in doc_tfs {
                let dl = *doc_lengths.get(item_id).unwrap_or(&0) as f64;
                let impact = Self::score(tf as f64, dl, idf, avgdl, parameters);
                term_postings.push(ImpactPosting {
                    item_id: item_id.clone(),
                    impact,
                });
            }
            postings.insert(term_id, term_postings);
        }

        let index = InvertedIndex::new(postings, num_docs);
        (index, term_mapping)
    }

    /// Build a stable term→u32 mapping (sorted alphabetically).
    pub fn build_term_id_map(term_freqs: &TermFreqTable) -> HashMap<String, u32> {
        let mut terms: Vec<&str> = term_freqs.keys().map(String::as_str).collect();
        terms.sort_unstable();
        terms.into_iter()
            .enumerate()
            .map(|(idx, term)| (term.to_owned(), idx as u32))
            .collect()
    }

    /// Prepare a BM25 query: map query terms to (term_id, query_weight) pairs.
    ///
    /// BM25 query_weight = QUANT_SCALE for every term (§2.6).
    /// Unknown terms (not in the mapping) are silently dropped.
    pub fn query_pairs(
        query_terms: &[String],
        term_mapping: &HashMap<String, u32>,
    ) -> Vec<(u32, i32)> {
        let mut seen = std::collections::HashSet::new();
        let mut result = Vec::new();
        for term in query_terms {
            if let Some(&term_id) = term_mapping.get(term) {
                if seen.insert(term_id) {
                    result.push((term_id, QUANT_SCALE));
                }
            }
        }
        result
    }
}
