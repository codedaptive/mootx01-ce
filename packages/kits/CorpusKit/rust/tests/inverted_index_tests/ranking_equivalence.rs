use super::*;

#[test]
fn resident_zero_score_hits_are_not_returned() {
    use corpus_kit::{BM25ResidentIndex, KeywordPostingsChange};

    let mut tf = TermFreqTable::new();
    let mut lengths = HashMap::new();
    let mut overlay = BM25ResidentIndex::new(&tf, &lengths);
    for d in 0..200 {
        let id = format!("d{d:03}");
        let mut terms = HashMap::from([("common".to_owned(), 1)]);
        if d == 0 { terms.insert("rare".to_owned(), 1); }
        let length = terms.len();
        for (term, &freq) in &terms {
            tf.entry(term.clone()).or_default().insert(id.clone(), freq);
        }
        lengths.insert(id.clone(), length);
        assert!(overlay.apply(&KeywordPostingsChange::new(id, terms, length, Some(vec![]))));
    }
    let main = BM25ResidentIndex::new(&tf, &lengths);
    let p = BM25Parameters::default();
    let mut failures = Vec::new();
    for (query, expected) in [
        (vec!["common".to_owned(), "rare".to_owned()], &["d000"][..]),
        (vec!["common".to_owned()], &[][..]),
    ] {
        let rows = [
            ("overlay", overlay.top_k(&query, 250, p, Algorithm::Wand)),
            ("main_wand", main.top_k(&query, 250, p, Algorithm::Wand)),
            ("main_block_max_wand", main.top_k(&query, 250, p, Algorithm::BlockMaxWand)),
            ("main_exhaustive", main.exhaustive_scan(&query, 250, p)),
            ("main_scoped", main.top_k_within(&query, 250, p, &|id| id <= "d009")),
        ];
        for (name, hits) in rows {
            let ids: Vec<_> = hits.iter().map(|hit| hit.item_id.as_str()).collect();
            if ids != expected { failures.push(format!("{name} {query:?}: expected {expected:?}, got {ids:?}")); }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn ranking_equivalence() {
    use corpus_kit::{BM25ResidentIndex, KeywordPostingsChange};
    for p in [BM25Parameters::default(), BM25Parameters::new(1.2, 0.75), BM25Parameters::new(1.2, 1.5)] {
        let mut seed = 0xDB25_0001u64;
        let mut draw = || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; seed };
        let mut tf = TermFreqTable::new();
        let mut dl = HashMap::new();
        for d in 0..300 {
            let id = format!("d{d:03}");
            dl.insert(id.clone(), (5 + draw() % 396) as usize);
            for t in 0..40 {
                if draw() % (t + 1) == 0 {
                    tf.entry(format!("t{t}")).or_default().insert(id.clone(), (30 / (1 + draw() % 30)) as usize);
                }
            }
        }
        tf.insert("gone".into(), HashMap::from([("d002".into(), 3)]));
        let mut resident = BM25ResidentIndex::new(&tf, &dl);
        for prior_terms in [None, Some(vec!["absent".into()]), Some(vec!["gone".into()])] {
            assert!(!resident.apply(&KeywordPostingsChange::new("d001".into(),
                HashMap::new(), 0, prior_terms)));
        }
        for (id, text) in [("d300", "new t0"), ("d001", "new t1"), ("d300", "t2"),
            ("d002", ""), ("d300", ""), ("d001", ""), ("d999", "")] {
            let prior = tf.iter_mut().filter_map(|(term, docs)| docs.remove(id).map(|_| term.clone())).collect();
            let terms: HashMap<String, usize> = text.split_whitespace().map(|t| (t.into(), 3)).collect();
            let length = terms.len() * 3;
            dl.remove(id);
            for (term, &freq) in &terms {
                dl.insert(id.into(), length);
                tf.entry(term.clone()).or_default().insert(id.into(), freq);
            }
            assert!(resident.apply(&KeywordPostingsChange::new(id.into(),
                terms, length, Some(prior))));
            assert_eq!(resident.document_count(), dl.len());
            assert_eq!(resident.total_length(), dl.values().sum::<usize>());
            let (fresh, map) = BM25Weighting::build(&tf, &dl, p);
            for query in ["new", "gone", "t0", "t1 t2", "new t0 t1", "t0 t2 t39 t2", "t3 t4 t5 t6"] {
                let q: Vec<_> = query.split_whitespace().map(str::to_owned).collect();
                let pairs = BM25Weighting::query_pairs(&q, &map);
                let even = |id: &str| id.as_bytes()[3] % 2 == 0;
                for k in [1, 5, 10, 400] {
                    let scan = fresh.exhaustive_scan(&pairs, k);
                    let bmw = resident.top_k(&q, k, p, Algorithm::BlockMaxWand);
                    assert_eq!(bmw, scan, "{id} {query} {k}");
                    assert_eq!(resident.top_k(&q, k, p, Algorithm::Wand), scan);
                    assert_eq!(resident.exhaustive_scan(&q, k, p), scan);
                    assert_eq!(resident.top_k_within(&q, k, p, &even), fresh.scoped_top_k(&pairs, k, &even));
                }
            }
        }
        assert_eq!((resident.tombstone_count(), resident.overlay_document_count()), (2, 0));
    }
}
