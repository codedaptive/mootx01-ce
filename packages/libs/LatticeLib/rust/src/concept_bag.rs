// concept_bag.rs — FDC encoder Steps 1–3 (concept bag construction)
//
// Steps:
//   1  tag — keep Noun/Verb tokens via WordClassTableCache (table fast path;
//            novel tokens classified via HMM), plus trusted tokens that resolve
//            to a Wikidata Q-ID concept (§3.2 relaxation)
//   2  canonicalize — normalize + stem each kept token, then lexicon lookup:
//            hit -> conceptID, miss -> stemmed surface form
//   3  accumulate — count occurrences (Steps 2 and 3 are one pass)
//
// The §3.2 relaxation keeps trusted Q-ID concepts regardless of word class.
// Weak short/numeric/function-word/code aliases stay as surface terms when POS
// admits them; they never carry Q-ID identity by themselves.
//
// WordClassTableCache::word_class is the Step-1 entry point. For table-resident
// tokens it returns the table classification in constant time. For novel tokens
// it falls back to the deterministic HMM/Viterbi tagger (`word_class::hmm_tag`),
// which uses integer Viterbi with no floating point, so its output is the same
// on every platform. Novel nouns and verbs identified by the HMM are kept in
// the bag. The default novel-token tagger is HMM; NLTagger is opt-in and
// Apple-only.
//
// Deterministic and pure given a fixed lexicon and word-class table.

mod build_bag;
mod build_bag_no_record;
mod build_bag_with_tagger;
mod build_encoder_bag;
mod build_encoder_bag_no_record;
mod build_encoder_bag_with_tagger;

use std::collections::HashMap;

pub use build_bag::build_bag;
pub use build_bag_no_record::build_bag_no_record;
pub use build_bag_with_tagger::build_bag_with_tagger;
pub use build_encoder_bag::build_encoder_bag;
pub use build_encoder_bag_no_record::build_encoder_bag_no_record;
pub use build_encoder_bag_with_tagger::build_encoder_bag_with_tagger;

/// A weighted concept bag: conceptID | surfaceForm -> count.
/// Keys are Q-IDs / wn: IDs when the token resolves in the lexicon, else the
/// bare stemmed surface form (which scores only against a signature carrying
/// the same string — cookbook §3.2 step 4).
pub type ConceptBag = HashMap<String, usize>;

const WEAK_QID_SURFACE_KEYS: &[&str] = &[
    "a", "an", "and", "are", "as", "at", "be", "but", "by", "for", "from", "if", "in", "into",
    "is", "it", "its", "of", "on", "or", "the", "to", "was", "we", "were", "with", "api", "app",
    "bash", "bin", "cli", "cmd", "dev", "etc", "file", "get", "git", "index", "key", "local",
    "lock", "prune", "put", "read", "run", "set", "signal", "src", "tmp", "usr", "valu", "value",
    "var",
];

fn is_weak_qid_surface_key(key: &str) -> bool {
    key.is_empty()
        || key.chars().count() < 3
        || key.chars().all(|c| c.is_ascii_digit())
        || WEAK_QID_SURFACE_KEYS.contains(&key)
}

fn qid_concept_allowed(token: &str, key: &str, concept: Option<&str>) -> bool {
    match concept {
        Some(c) if c.starts_with('Q') => {
            !is_weak_qid_surface_key(key) && !token.chars().any(|c| c.is_ascii_digit())
        }
        _ => false,
    }
}

fn concept_for_bag<'a>(token: &str, key: &str, concept: Option<&'a str>) -> Option<&'a str> {
    match concept {
        Some(c) if c.starts_with('Q') && !qid_concept_allowed(token, key, concept) => None,
        other => other,
    }
}
