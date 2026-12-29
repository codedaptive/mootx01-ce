// fdc_matcher/build_source_term_ids.rs — build_source_term_ids, construction phase M6.

use super::SourceTermIds;
use crate::fdc_signatures::FdcSignatureSources;
use std::collections::{HashMap, HashSet};

/// M6 source_term_ids + own_idf: per code, the label/alias/title/article sets
/// interned against `term_to_id` (a source term with no ID is dropped), and
/// idf over the code-owned sets only. A code is counted once per term even when
/// the term appears in several source sets.
pub(super) fn build_source_term_ids(
    source_terms: &HashMap<String, FdcSignatureSources>,
    term_to_id: &HashMap<String, usize>,
    term_count: usize,
) -> (HashMap<String, SourceTermIds>, Vec<f64>) {
    let mut source_term_ids: HashMap<String, SourceTermIds> =
        HashMap::with_capacity(source_terms.len());
    let mut own_df: Vec<usize> = vec![0; term_count];
    // last_counted[id] is the iteration position of the last code that counted
    // `id`. Each code therefore counts a term once, however many of its source sets
    // carry it, with no sort or dedup of the combined list.
    let mut last_counted: Vec<usize> = vec![usize::MAX; term_count];
    for (position, (code, sources)) in source_terms.iter().enumerate() {
        let encode = |terms: &HashSet<String>| {
            let mut ids: Vec<usize> = Vec::with_capacity(terms.len());
            for term in terms {
                if let Some(&id) = term_to_id.get(term.as_str()) {
                    ids.push(id);
                }
            }
            // Ascending order is kept: owned_evidence sums weights over each list in
            // this order, and the f64 result depends on it. Ids are distinct (the
            // interning is injective), so no dedup is needed.
            ids.sort_unstable();
            ids
        };
        let encoded = SourceTermIds {
            label: encode(&sources.label),
            alias: encode(&sources.alias),
            title: encode(&sources.title),
            article: encode(&sources.article),
        };
        for set in [&encoded.label, &encoded.alias, &encoded.title, &encoded.article] {
            for &id in set {
                if last_counted[id] != position {
                    last_counted[id] = position;
                    own_df[id] += 1;
                }
            }
        }
        source_term_ids.insert(code.clone(), encoded);
    }
    let own_n = source_term_ids.len().max(1) as f64;
    let mut own_idf_by_id = vec![0.0f64; term_count];
    for (id, count) in own_df.into_iter().enumerate() {
        if count > 0 {
            own_idf_by_id[id] = (own_n / count as f64).ln();
        }
    }
    (source_term_ids, own_idf_by_id)
}
