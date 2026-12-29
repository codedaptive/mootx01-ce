// fdc_matcher/build_index_by_id.rs — build_index_by_id, construction phase M3.

use std::collections::HashMap;

/// M3 index_by_id: TermID -> the codes whose signature contains that term, as
/// CodeIndex values into the returned `code_names`. Codes are numbered in
/// ascending String order and pushed in that order, so every list is already
/// ascending: no per-list sort. Each code name is cloned once, not once per term.
pub(super) fn build_index_by_id(
    sig_term_ids: &HashMap<String, Vec<usize>>,
    term_count: usize,
) -> (Vec<String>, Vec<Vec<usize>>) {
    let mut ordered: Vec<(&String, &Vec<usize>)> = sig_term_ids.iter().collect();
    ordered.sort_unstable_by(|a, b| a.0.cmp(b.0));
    let mut index_by_id: Vec<Vec<usize>> = vec![Vec::new(); term_count];
    for (code_index, (_, ids)) in ordered.iter().enumerate() {
        for &id in ids.iter() {
            index_by_id[id].push(code_index);
        }
    }
    let code_names: Vec<String> = ordered.into_iter().map(|(code, _)| code.clone()).collect();
    (code_names, index_by_id)
}
