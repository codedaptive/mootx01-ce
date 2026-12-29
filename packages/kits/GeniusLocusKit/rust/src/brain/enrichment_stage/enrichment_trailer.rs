// brain/enrichment_stage/enrichment_trailer.rs — the grammar-v1 trailer of an
// item's content. Over 150 lines: `enrichment_trailer` is one 156-line
// function, and cutting it needs a logic edit.

use super::grammar_safe::grammar_safe;
use super::{ENRICHMENT_MAX_FACTS, MAX_PHRASE_WORDS, MIN_NOUN_LENGTH, STOPWORDS};

// Grammar-v1 trailer delimiters — used by enrichment_trailer only.
// The BM25 supplement path reads from ssc_facts directly (no scanning).
const TRAILER_OPEN: &str = "(*[";
const TRAILER_CLOSE: &str = "]*)";

/// Builds the grammar-v1 trailer for an item's verbatim content, or ""
/// when no noun anchors.
pub fn enrichment_trailer(content: &str) -> String {
    let mut facts: Vec<(&'static str, String)> = Vec::new();
    let mut seen_values: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut seen_nouns: std::collections::HashSet<String> = std::collections::HashSet::new();

    // MULTI-WORD ENTITY PRE-PASS (p2.2): greedy longest-match against the
    // vendored multi-word labels; matched tokens are consumed so the
    // single-token pass never re-anchors phrase fragments.
    let tokens: Vec<String> = content
        .split(|c: char| !c.is_alphabetic())
        .filter(|t| !t.is_empty())
        .map(|t| t.to_lowercase())
        .collect();
    let mut consumed: std::collections::HashSet<usize> = std::collections::HashSet::new();
    let mut i = 0;
    while i < tokens.len() && facts.len() < ENRICHMENT_MAX_FACTS {
        let mut matched = false;
        let mut n = MAX_PHRASE_WORDS.min(tokens.len() - i);
        while n >= 2 {
            let phrase = tokens[i..i + n].join(" ");
            if let Some(qid) = lattice_lib::qid_facts::qid_for_phrase(&phrase) {
                for k in i..i + n {
                    consumed.insert(k);
                }
                if seen_values.insert(format!("entity:{phrase}")) {
                    facts.push(("entity", phrase.clone()));
                }
                if facts.len() < ENRICHMENT_MAX_FACTS {
                    if let Some(country) = lattice_lib::qid_facts::country_label(qid) {
                        let country = grammar_safe(country);
                        if facts.len() < ENRICHMENT_MAX_FACTS
                            && seen_values.insert(format!("place:{phrase}"))
                        {
                            facts.push(("place", phrase.clone()));
                        }
                        if facts.len() < ENRICHMENT_MAX_FACTS
                            && seen_values.insert(format!("country:{country}"))
                        {
                            facts.push(("country", country));
                        }
                    }
                }
                if facts.len() < ENRICHMENT_MAX_FACTS {
                    if let Some(parent) = lattice_lib::qid_closure::ancestors(qid).first() {
                        if let Some(kind) = lattice_lib::qid_facts::label(parent) {
                            let kind = grammar_safe(kind);
                            if seen_values.insert(format!("kind:{kind}")) {
                                facts.push(("kind", kind));
                            }
                        }
                    }
                }
                i += n;
                matched = true;
                break;
            }
            n -= 1;
        }
        if !matched {
            i += 1;
        }
    }

    let mut token_index_iter = 0usize;
    for raw in content.split(|c: char| !c.is_alphabetic()) {
        if raw.is_empty() {
            continue;
        }
        let this_index = token_index_iter;
        token_index_iter += 1;
        if consumed.contains(&this_index) {
            continue;
        }
        if facts.len() >= ENRICHMENT_MAX_FACTS {
            break;
        }
        let token = raw.to_lowercase();
        if token.chars().count() < MIN_NOUN_LENGTH
            || STOPWORDS.contains(&token.as_str())
            || seen_nouns.contains(&token)
            || lattice_lib::word_class_table::word_class_no_record(&token) != lattice_lib::WordClass::Noun
        {
            continue;
        }
        seen_nouns.insert(token.clone());

        let anchor = eidetic_lib::lookup(&token);
        // Root-class anchors ("000" — general works) are junk facts:
        // filler tokens like "yeah" resolve there. Skip them.
        if anchor.code.is_empty() || anchor.code == "000" {
            continue;
        }
        if seen_values.insert(format!("entity:{token}")) {
            facts.push(("entity", token.clone()));
        }
        // Wikidata property subset (DECISION v0.2): when the anchor carries
        // a Q-ID, the vendored facts beat the FDC frame — `kind` from the
        // first taxonomic ancestor's label, `place` + `country` from P17.
        // The FDC frame label remains the `fdc` fact and the kind fallback.
        let mut kind_emitted = false;
        if let Some(qid) = anchor.wikidata_qid.as_deref().filter(|q| !q.is_empty()) {
            if facts.len() < ENRICHMENT_MAX_FACTS {
                if let Some(country) = lattice_lib::qid_facts::country_label(qid) {
                    let country = grammar_safe(country);
                    if seen_values.insert(format!("place:{token}")) {
                        facts.push(("place", token.clone()));
                    }
                    if facts.len() < ENRICHMENT_MAX_FACTS
                        && seen_values.insert(format!("country:{country}"))
                    {
                        facts.push(("country", country));
                    }
                }
            }
            if facts.len() < ENRICHMENT_MAX_FACTS {
                if let Some(parent) = lattice_lib::qid_closure::ancestors(qid).first() {
                    if let Some(kind) = lattice_lib::qid_facts::label(parent) {
                        let kind = grammar_safe(kind);
                        if seen_values.insert(format!("kind:{kind}")) {
                            facts.push(("kind", kind));
                            kind_emitted = true;
                        }
                    }
                }
            }
        }
        if facts.len() < ENRICHMENT_MAX_FACTS {
            if let Some(label) = lattice_lib::fdc_runtime::Fdc::label(&anchor.code) {
                let label = grammar_safe(&label);
                if seen_values.insert(format!("fdc:{label}")) {
                    facts.push(("fdc", label));
                }
            }
        }
        if !kind_emitted && facts.len() < ENRICHMENT_MAX_FACTS {
            if let Some(parent) = lattice_lib::fdc_runtime::Fdc::ancestors(&anchor.code).first() {
                if let Some(kind) = lattice_lib::fdc_runtime::Fdc::label(parent) {
                    let kind = grammar_safe(&kind);
                    if seen_values.insert(format!("kind:{kind}")) {
                        facts.push(("kind", kind));
                    }
                }
            }
        }
    }

    if facts.is_empty() {
        return String::new();
    }
    let body = facts
        .iter()
        .map(|(l, v)| format!("{l}: {v}"))
        .collect::<Vec<_>>()
        .join(", ");
    format!(" {TRAILER_OPEN} {body} {TRAILER_CLOSE}")
}
