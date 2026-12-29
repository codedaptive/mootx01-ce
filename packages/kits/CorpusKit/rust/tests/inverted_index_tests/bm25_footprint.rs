use corpus_kit::{BM25ResidentIndex, KeywordCorpusCounts, KeywordPostingsChange, TermFreqTable};
use std::collections::HashMap;

#[test]
fn footprint() {
    for (postings, terms, documents, bytes) in [
        (0, 0, 0, 0), (10, 4, 3, 920), (1, 0, 0, 12),
        (0, 1, 0, 128), (0, 0, 1, 96), (i64::MAX as u64, 0, 0, i64::MAX as u64),
        (0, i64::MAX as u64, 1, i64::MAX as u64),
    ] {
        assert_eq!(BM25ResidentIndex::footprint(postings, terms, documents), bytes);
    }
}

#[test]
fn held_footprint_after() {
    for changes in [
        vec![("c", "gamma", "")],
        vec![("c", "gamma", ""), ("c", "alpha", "gamma")],
        vec![("a", "gamma", "alpha beta")],
        vec![("a", "", "alpha beta")],
        vec![("c", "gamma", ""), ("c", "", "gamma")],
        vec![("a", "gamma", "alpha beta"), ("a", "beta", "gamma")],
    ] {
        let tf = TermFreqTable::from([
            ("alpha".into(), HashMap::from([("a".into(), 1)])),
            ("beta".into(), HashMap::from([("a".into(), 1), ("b".into(), 1)])),
        ]);
        let mut index = BM25ResidentIndex::new(&tf, &HashMap::from([("a".into(), 2), ("b".into(), 1)]));
        let batch: Vec<_> = changes.iter().map(|(id, next, prior)| KeywordPostingsChange::new(
            (*id).into(), next.split_whitespace().map(|t| (t.into(), 1)).collect(),
            next.split_whitespace().count(), Some(prior.split_whitespace().map(str::to_owned).collect()),
        )).collect();
        let predicted = index.held_footprint_after(&batch);
        for change in &batch { assert!(index.apply(change)); }
        assert_eq!(predicted, index.held_footprint(), "{changes:?}");
    }
}

#[test]
fn corpus_counts() {
    for (changes, expected) in [
        (vec![("c", "gamma", "")], (3, 4, 4, 3)),
        (vec![("c", "gamma", ""), ("c", "alpha", "gamma")], (3, 4, 4, 2)),
        (vec![("a", "gamma", "alpha beta")], (2, 2, 2, 2)),
        (vec![("a", "", "alpha beta")], (1, 1, 1, 1)),
        (vec![("c", "gamma", ""), ("c", "", "gamma")], (2, 3, 3, 2)),
        (vec![("a", "gamma", "alpha beta"), ("a", "beta", "gamma")], (2, 2, 2, 1)),
    ] {
        let tf = TermFreqTable::from([
            ("alpha".into(), HashMap::from([("a".into(), 1)])),
            ("beta".into(), HashMap::from([("a".into(), 1), ("b".into(), 1)])),
        ]);
        let mut index = BM25ResidentIndex::new(&tf, &HashMap::from([("a".into(), 2), ("b".into(), 1)]));
        for (id, next, prior) in &changes {
            assert!(index.apply(&KeywordPostingsChange::new((*id).into(),
                next.split_whitespace().map(|t| (t.into(), 1)).collect(), next.split_whitespace().count(),
                Some(prior.split_whitespace().map(str::to_owned).collect()))));
        }
        assert_eq!(index.corpus_counts(), KeywordCorpusCounts { documents: expected.0, total_length: expected.1,
            postings: expected.2, distinct_terms: expected.3 }, "{changes:?}");
    }
}
