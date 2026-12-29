// brain/enrichment_stage/facts.rs — the bare pair list for the
// `drawers.ssc_facts` column.

use super::grammar_safe::grammar_safe;
use super::{ENRICHMENT_MAX_FACTS, MIN_NOUN_LENGTH, STOPWORDS};

/// Returns the bare comma-separated pair list for the `drawers.ssc_facts`
/// column (schema 19), or `None` when no facts can be derived. Word-class path
/// only (no named-entity tagger), so values differ by design.
///
/// Output format: `"entity: louvre, place: paris"` — no grammar-v1 delimiters.
/// Stop list applied: STOPWORDS blocks function words and evaluative adjectives.
/// Proper-noun preference: tokens that appear capitalised in the source text
/// are ranked before lowercase nouns (visited before the others in the
/// single-token pass below).
pub fn facts(content: &str) -> Option<String> {
    let mut pairs: Vec<(&'static str, String)> = Vec::new();
    let mut seen_values: std::collections::HashSet<String> = std::collections::HashSet::new();

    let mut indexed_tokens: Vec<(String, bool)> = content
        .split(|c: char| !c.is_alphabetic())
        .filter(|t| !t.is_empty())
        .map(|t| {
            let is_cap = t.chars().next().map(|c| c.is_uppercase()).unwrap_or(false);
            (t.to_lowercase(), is_cap)
        })
        .collect();

    // Proper-noun preference: process capitalised tokens before lowercase ones.
    indexed_tokens.sort_by_key(|(_, is_cap)| if *is_cap { 0 } else { 1 });

    for (token, _) in &indexed_tokens {
        if pairs.len() >= ENRICHMENT_MAX_FACTS {
            break;
        }
        if token.chars().count() < MIN_NOUN_LENGTH
            || STOPWORDS.contains(&token.as_str())
            || seen_values.contains(&format!("entity:{token}"))
            || lattice_lib::word_class_table::word_class_no_record(token)
                != lattice_lib::WordClass::Noun
        {
            continue;
        }
        let anchor = eidetic_lib::lookup(token);
        if anchor.code.is_empty() || anchor.code == "000" {
            continue;
        }
        if seen_values.insert(format!("entity:{token}")) {
            pairs.push(("entity", token.clone()));
        }
        if pairs.len() < ENRICHMENT_MAX_FACTS {
            if let Some(qid) = &anchor.wikidata_qid {
                if !qid.is_empty() {
                    if let Some(country) = lattice_lib::qid_facts::country_label(qid) {
                        let country = grammar_safe(country);
                        if seen_values.insert(format!("place:{token}")) {
                            pairs.push(("place", token.clone()));
                        }
                        if pairs.len() < ENRICHMENT_MAX_FACTS
                            && seen_values.insert(format!("country:{country}"))
                        {
                            pairs.push(("country", country));
                        }
                    }
                }
            }
        }
    }

    if pairs.is_empty() {
        return None;
    }
    Some(
        pairs
            .iter()
            .map(|(l, v)| format!("{l}: {v}"))
            .collect::<Vec<_>>()
            .join(", "),
    )
}
