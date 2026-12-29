// codechi:test zut
//! Unit tests for the terms module.

use super::normalized_terms::normalized_terms;

#[test]
fn test_normalized_terms_basic() {
    // "running" → "runn" (strip "ing", len "running"=7 > 3+3=6 ✓)
    let terms = normalized_terms("running fast");
    assert!(terms.contains(&"runn".to_string()), "got {:?}", terms);
    assert!(terms.contains(&"fast".to_string()));
}

#[test]
fn test_normalized_terms_stopwords() {
    // "a", "the", "and" should be dropped.
    let terms = normalized_terms("a the and hello");
    assert!(!terms.contains(&"a".to_string()));
    assert!(!terms.contains(&"the".to_string()));
    assert!(!terms.contains(&"and".to_string()));
    assert!(terms.contains(&"hello".to_string()));
}

#[test]
fn test_normalized_terms_stemmer_order() {
    // "shipped" → stem "ed" → "shipp" (len 7 > 2+3=5 ✓)
    let terms = normalized_terms("shipped");
    assert_eq!(terms, vec!["shipp".to_string()]);
}

#[test]
fn test_normalized_terms_too_short_after_stem_not_applied() {
    // "beds" → try "s": len 4, 4 > 1+3=4 is FALSE, so no stem.
    // Result: "beds" (length 4 >= 2, not a stopword).
    let terms = normalized_terms("beds");
    // len("beds") = 4 > 1+3 = 4 is False, so no suffix stripped.
    assert_eq!(terms, vec!["beds".to_string()]);
}
