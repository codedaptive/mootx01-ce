use corpus_kit::{BM25ResidentIndex, KeywordPostingsChange, TermFreqTable};
use std::collections::HashMap;

#[test]
fn passes_rebuild_bound() {
    for (main, removed, added, expected) in [
        (0, 0, 1024, false), (0, 0, 1025, true),
        (20, 10, 1014, false), (20, 10, 1015, true),
        (20_000, 0, 2000, false), (20_000, 0, 2001, true),
    ] {
        let lengths: HashMap<_, _> = (0..main).map(|n| (format!("m{n}"), 1)).collect();
        let mut terms = TermFreqTable::new();
        terms.insert("main".into(), lengths.clone());
        let mut index = BM25ResidentIndex::new(&terms, &lengths);
        for n in 0..removed {
            assert!(index.apply(&KeywordPostingsChange::new(
                format!("m{n}"), HashMap::new(), 0, Some(vec!["main".into()]),
            )));
        }
        for n in 0..added {
            assert!(index.apply(&KeywordPostingsChange::new(
                format!("a{n}"), HashMap::from([("new".into(), 1)]), 1, Some(vec![]),
            )));
        }
        assert_eq!(index.seam_passes_rebuild_bound(), expected, "main={main} removed={removed} added={added}");
    }
}
