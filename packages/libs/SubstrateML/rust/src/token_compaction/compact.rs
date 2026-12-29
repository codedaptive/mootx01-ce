// token_compaction/compact.rs
//
// `compact`: Apply the §7.6 transform.

use super::lowercase_core::lowercase_core;
use super::migrate::migrate;
use super::phrase_match::phrase_match;
use super::stopwords::STOPWORDS;
use super::trailing_punctuation::trailing_punctuation;
use super::{normalize_unicode_punctuation, recapitalize_sentences};

/// Apply the §7.6 transform. Pure; deterministic; bit-identical across implementations.
pub fn compact(text: &str) -> String {
    let normalized = normalize_unicode_punctuation(text);
    let tokens: Vec<&str> = normalized.split_whitespace().collect();
    if tokens.is_empty() {
        return String::new();
    }
    let cores: Vec<String> = tokens.iter().map(|t| lowercase_core(t)).collect();

    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        // Rule 3: longest phrase match at this position.
        if let Some((match_len, replacement)) = phrase_match(&cores, i) {
            let trailing = trailing_punctuation(tokens[i + match_len - 1]);
            if replacement.is_empty() {
                migrate(&trailing, &mut out);
            } else {
                let mut words: Vec<String> =
                    replacement.iter().map(|w| (*w).to_string()).collect();
                let last = words.len() - 1;
                words[last].push_str(&trailing);
                out.extend(words);
            }
            i += match_len;
            continue;
        }
        // Rule 2: single-word drop. cores[i] has been ASCII-lowercased by
        // lowercase_core (called once per token at the top of compact), so "The"
        // matches the "the" entry. Only non-ASCII uppercase survives that fold and
        // cannot match a lowercase table entry. Numbers survive (rule 1) because
        // no table entry contains a digit.
        if STOPWORDS.contains(&cores[i].as_str()) {
            let trailing = trailing_punctuation(tokens[i]);
            migrate(&trailing, &mut out);
            i += 1;
            continue;
        }
        out.push(tokens[i].to_string());
        i += 1;
    }

    recapitalize_sentences(&out.join(" "))
}
