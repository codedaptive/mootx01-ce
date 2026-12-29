use corpus_kit::{BM25ResidentIndex, KeywordPostingsChange, TermFreqTable};
use std::collections::HashMap;

#[test]
fn rejects_unverifiable_prior() {
    let tf = TermFreqTable::from([
        ("a".into(), HashMap::from([("x".into(), 1)])),
        ("c".into(), HashMap::from([("x".into(), 1)])),
    ]);
    for (item, prior, expected) in [
        ("x", None, false), ("x", Some(vec![]), false), ("x", Some(vec!["absent"]), false),
        ("x", Some(vec!["other"]), false), ("x", Some(vec!["a"]), false),
        ("x", Some(vec!["a", "a"]), false), ("x", Some(vec!["a", "c", "other"]), false),
        ("y", None, false), ("y", Some(vec![]), false), ("y", Some(vec!["other", "a"]), false),
        ("X", None, false), ("X", Some(vec![]), true), ("X", Some(vec!["a"]), false),
    ] {
        let mut resident = BM25ResidentIndex::new(&tf, &HashMap::from([("x".into(), 2)]));
        assert!(resident.apply(&KeywordPostingsChange::new(
            "y".into(), HashMap::from([("other".into(), 1)]), 1, Some(vec![]),
        )));
        let applied = resident.apply(&KeywordPostingsChange::new(
            item.into(), HashMap::from([("b".into(), 1)]), 1,
            prior.as_ref().map(|terms| terms.iter().map(|t| t.to_string()).collect()),
        ));
        assert_eq!(applied, expected, "{item} {prior:?}");
        assert_eq!(resident.document_count(), if expected { 3 } else { 2 });
        assert_eq!(resident.tombstone_count(), 0);
        assert_eq!(resident.document_frequency("other"), 1);
        assert_eq!(resident.document_frequency("b"), if expected { 1 } else { 0 });
        if item == "X" && prior == Some(vec!["a"]) {
            assert!(resident.apply(&KeywordPostingsChange::new(
                "X".into(), HashMap::from([("a".into(), 1)]), 1, Some(vec![]),
            )));
            assert_eq!(resident.document_frequency("a"), 2);
        }
    }
}
