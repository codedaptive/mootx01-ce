// fdc_matcher/build_sig_term_ids.rs — build_sig_term_ids, construction phase M2.

use std::collections::{HashMap, HashSet};

/// M2 sig_term_ids: code -> ascending TermIDs of its recall terms. Every recall
/// term was interned by M1, so no term is dropped here.
pub(super) fn build_sig_term_ids(
    sig_terms: &HashMap<String, HashSet<String>>,
    term_to_id: &HashMap<String, usize>,
) -> HashMap<String, Vec<usize>> {
    let mut sig_term_ids: HashMap<String, Vec<usize>> = HashMap::with_capacity(sig_terms.len());
    for (code, terms) in sig_terms {
        let mut ids: Vec<usize> = Vec::with_capacity(terms.len());
        for t in terms {
            if let Some(&id) = term_to_id.get(t.as_str()) {
                ids.push(id);
            }
        }
        ids.sort_unstable();
        sig_term_ids.insert(code.clone(), ids);
    }
    sig_term_ids
}
