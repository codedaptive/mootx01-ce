// codechi:test zit
//! find_by_keyword: matches, the distinct-item limit, literal wildcards, substrings,
//! no match, overlap with find_nearest.

use super::*;

#[test]
fn find_by_keyword_returns_matching_items() {
    let store = fresh_store();
    seed_corpus(&store, "minilm");
    let hits = store.find_by_keyword("alpha", 10).expect("find_by_keyword");
    assert_eq!(hits, vec!["alpha-doc".to_string()]);
}

/// `limit` counts DISTINCT item IDs, not table rows. The vectors table
/// holds many rows per item (one binary row per model slot, plus float
/// rows), so a row-scoped limit silently shrinks the probe window ~10× on
/// production ensembles — the contradiction hunter and
/// VectorSimilaritySignal both size their sweeps in ITEMS. Regression:
/// three items under two models each (6 rows); limit 3 must return all
/// three items, not the two items the first three rows dedupe to.
#[test]
fn find_by_keyword_limit_counts_distinct_items_not_rows() {
    let store = fresh_store();
    let engram = Engram::new(1, 2, 3, 4);
    for item in ["probe-a", "probe-b", "probe-c"] {
        for model in ["model-one", "model-two"] {
            store
                .add_vector(item, &engram, model, "1.0", FILED_AT_1)
                .expect("add_vector");
        }
    }
    let hits = store.find_by_keyword("probe", 3).expect("find_by_keyword");
    assert_eq!(
        hits,
        vec![
            "probe-a".to_string(),
            "probe-b".to_string(),
            "probe-c".to_string()
        ],
        "limit must count distinct items — a row-scoped limit returns only the items the first N rows cover"
    );
}

/// Files one binary row per item under model "m", for the literal-match tests.
fn store_with_items(items: &[&str]) -> VectorStore {
    let store = fresh_store();
    let engram = Engram::new(1, 2, 3, 4);
    for item in items {
        store.add_vector(item, &engram, "m", "1", FILED_AT_1).expect("add_vector");
    }
    store
}

/// `_` in the query is a literal underscore, not a one-character wildcard.
#[test]
fn find_by_keyword_underscore_matches_literally() {
    let store = store_with_items(&["a_c", "abc"]);
    let hits = store.find_by_keyword("a_c", 10).expect("find_by_keyword");
    assert_eq!(hits, vec!["a_c".to_string()]);
}

/// `%` in the query is a literal percent sign, not an any-run wildcard.
#[test]
fn find_by_keyword_percent_matches_literally() {
    let store = store_with_items(&["50%off", "50xoff"]);
    let hits = store.find_by_keyword("50%", 10).expect("find_by_keyword");
    assert_eq!(hits, vec!["50%off".to_string()]);
}

/// A backslash in the query is a literal backslash: it neither escapes the
/// character after it nor drops out of the match.
#[test]
fn find_by_keyword_backslash_matches_literally() {
    let store = store_with_items(&[r"a\_c", r"a\xc", "a_c"]);
    let hits = store.find_by_keyword(r"a\_c", 10).expect("find_by_keyword");
    assert_eq!(hits, vec![r"a\_c".to_string()]);
}

/// A query with no wildcard characters still matches as a substring.
#[test]
fn find_by_keyword_plain_query_matches_substring() {
    let store = store_with_items(&["prefix-needle-suffix", "needle", "other"]);
    let hits = store.find_by_keyword("needle", 10).expect("find_by_keyword");
    assert_eq!(hits, vec!["needle".to_string(), "prefix-needle-suffix".to_string()]);
}

#[test]
fn find_by_keyword_returns_empty_for_no_match() {
    let store = fresh_store();
    seed_corpus(&store, "minilm");
    let hits = store.find_by_keyword("zebra", 10).expect("find_by_keyword");
    assert!(hits.is_empty());
}

#[test]
fn hybrid_find_nearest_and_find_by_keyword_overlap() {
    let store = fresh_store();
    seed_corpus(&store, "minilm");
    let probe = Engram::new(0, 0, 0, 0);

    let nearest = store
        .find_nearest(&probe, "minilm", 4)
        .expect("find_nearest");
    let keyword = store.find_by_keyword("alpha", 10).expect("find_by_keyword");

    assert!(nearest.iter().any(|m| m.item_id == "alpha-doc"));
    assert!(keyword.contains(&"alpha-doc".to_string()));
}
