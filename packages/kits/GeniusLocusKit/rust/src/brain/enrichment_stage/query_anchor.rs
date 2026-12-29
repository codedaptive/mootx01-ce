// brain/enrichment_stage/query_anchor.rs — the one lattice anchor a recall
// query is about.

use super::{MAX_PHRASE_WORDS, MIN_NOUN_LENGTH, STOPWORDS};

/// Query-side lattice anchoring: derives the ONE §8.3 lattice
/// anchor a recall query is "about", using the SAME selection rules as
/// `enrichment_trailer` (multi-word phrase pre-pass, then the first anchoring
/// noun) so the query and the drawer sides anchor in the same code space.
/// Returns `(udc_code, qid)` — udc_code is the drawer-side FDC code ("" for
/// phrase anchors, which carry no FDC code); qid is "" when the anchoring
/// term has none. Unanchorable query → ("", "") and the lattice reduction
/// signal stays neutral.
pub fn query_anchor(text: &str) -> (String, String) {
    let tokens: Vec<String> = text
        .split(|c: char| !c.is_alphabetic())
        .filter(|t| !t.is_empty())
        .map(|t| t.to_lowercase())
        .collect();

    // Multi-word phrase pass — the first phrase hit anchors the query.
    let mut i = 0usize;
    while i < tokens.len() {
        let mut n = MAX_PHRASE_WORDS.min(tokens.len() - i);
        while n >= 2 {
            let phrase = tokens[i..i + n].join(" ");
            if let Some(qid) = lattice_lib::qid_facts::qid_for_phrase(&phrase) {
                return (String::new(), qid.to_string());
            }
            n -= 1;
        }
        i += 1;
    }

    // Single-token pass — the first anchoring noun wins.
    for token in &tokens {
        if token.chars().count() < MIN_NOUN_LENGTH
            || STOPWORDS.contains(&token.as_str())
            || lattice_lib::word_class_table::word_class_no_record(token) != lattice_lib::WordClass::Noun
        {
            continue;
        }
        let anchor = eidetic_lib::lookup(token);
        if anchor.code.is_empty() || anchor.code == "000" {
            continue;
        }
        return (anchor.code, anchor.wikidata_qid.unwrap_or_default());
    }
    (String::new(), String::new())
}
