// fdc_matcher/build_idf_by_id.rs — build_idf_by_id, construction phase M4.

use std::collections::HashMap;

/// M4 idf: idf[id] = ln(N / df[id]), where N is the number of code signatures
/// and df[id] is how many of them contain the term. A term present in every
/// signature has idf 0.
pub(super) fn build_idf_by_id(sig_term_ids: &HashMap<String, Vec<usize>>, term_count: usize) -> Vec<f64> {
    let n = sig_term_ids.len() as f64;
    let mut df: Vec<usize> = vec![0usize; term_count];
    for ids in sig_term_ids.values() {
        for &id in ids {
            df[id] += 1;
        }
    }
    let mut idf_by_id: Vec<f64> = vec![0.0f64; term_count];
    for id in 0..term_count {
        if df[id] > 0 {
            idf_by_id[id] = (n / df[id] as f64).ln();
        }
    }
    idf_by_id
}
