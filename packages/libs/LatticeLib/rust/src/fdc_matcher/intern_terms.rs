// fdc_matcher/intern_terms.rs — intern_terms, construction phase M1.

use std::collections::{HashMap, HashSet};

/// M1 intern: every distinct recall term gets a dense TermID, assigned in
/// ascending String order. ID order is what the sorted f64 sums downstream
/// depend on.
pub(super) fn intern_terms(sig_terms: &HashMap<String, HashSet<String>>) -> HashMap<String, usize> {
    // Dedupe on borrowed keys, so a term is cloned once however many signatures
    // carry it.
    let mut distinct: HashSet<&str> = HashSet::new();
    for terms in sig_terms.values() {
        for t in terms {
            distinct.insert(t.as_str());
        }
    }
    // str and String order identically (byte-wise), so sorting the borrowed keys
    // gives the ascending String order that the ID assignment depends on.
    let mut sorted: Vec<&str> = distinct.into_iter().collect();
    sorted.sort_unstable();
    let mut term_to_id: HashMap<String, usize> = HashMap::with_capacity(sorted.len());
    for (id, term) in sorted.into_iter().enumerate() {
        term_to_id.insert(term.to_owned(), id);
    }
    term_to_id
}
