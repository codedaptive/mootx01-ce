use std::collections::HashMap;

use super::ReducedVocabulary;

/// Select the shared reduced vocabulary from maintained term-document counts.
///
/// No-op when the full vocab already fits `cap` (small estates and every
/// conformance fixture train an unchanged basis). Above `cap`: drop hapax
/// (`df < 2`) and rank the remainder by document frequency DESCENDING,
/// tie-broken by UTF-8 byte order of the term; keep the top `cap`.
pub fn select_reduced_vocabulary(
    vocab: &HashMap<String, usize>,
    df_counts: &HashMap<usize, usize>,
    _document_count: usize,
    cap: usize,
) -> ReducedVocabulary {
    let full_size = vocab.len();

    // No-op below the cap: keep the FULL vocabulary in its existing column
    // order, so estates whose vocab already fits K (incl. all conformance
    // fixtures) train a basis byte-identical to the unreduced vocabulary.
    if full_size <= cap.max(1) {
        let mut kept_terms: Vec<String> = vec![String::new(); full_size];
        for (term, &idx) in vocab {
            if idx < full_size {
                kept_terms[idx] = term.clone();
            }
        }
        let mut identity: HashMap<usize, usize> = HashMap::with_capacity(full_size);
        for i in 0..full_size {
            identity.insert(i, i);
        }
        return ReducedVocabulary {
            kept_terms,
            term_to_column: vocab.clone(),
            full_index_to_column: identity,
        };
    }

    // Above the cap: drop hapax, then rank by (df desc, term utf8 asc), top-K.
    let mut candidates: Vec<(&str, usize, usize)> = Vec::with_capacity(full_size);
    for (term, &full_index) in vocab {
        let df = *df_counts.get(&full_index).unwrap_or(&0);
        if df >= 2 {
            candidates.push((term.as_str(), full_index, df));
        }
    }
    // df descending, then term bytes ascending — a strict total order
    // (terms are unique) independent of HashMap iteration order.
    candidates.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(b.0)));

    let kept_count = cap.min(candidates.len());
    let mut kept_terms = Vec::with_capacity(kept_count);
    let mut term_to_column = HashMap::with_capacity(kept_count);
    let mut full_index_to_column = HashMap::with_capacity(kept_count);
    for (col, &(term, full_index, _df)) in candidates.iter().take(kept_count).enumerate() {
        kept_terms.push(term.to_string());
        term_to_column.insert(term.to_string(), col);
        full_index_to_column.insert(full_index, col);
    }
    ReducedVocabulary {
        kept_terms,
        term_to_column,
        full_index_to_column,
    }
}
