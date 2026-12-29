// codechi:test zut
// Past 150 lines: the SPARSE-0 to SPARSE-5 cases, numbered as one set, checking the scoped, WAND and BMW top-k reads against the exhaustive scan.
use super::*;

// MARK: — SPARSE-0: the scoped read ranks only admitted items

/// `scoped_top_k` ranks the admitted items exactly as the exhaustive scan
/// would rank them alone: doc2 is the estate-wide best, and a scope that
/// excludes it returns doc3 then doc4 in exhaustive order — the scope-first
/// read a wing-scoped recall relies on.
#[test]
fn sparse0_scoped_top_k_ranks_only_admitted_items() {
    let index = make_index(
        vec![
            (0, vec![("doc1", 300), ("doc2", 100), ("doc4", 200)]),
            (1, vec![("doc2", 400), ("doc3", 500), ("doc4", 100)]),
            (2, vec![("doc1", 50),  ("doc3", 150)]),
        ],
        4,
    );
    let query = bm25_query(&[0, 1]);
    let scoped = index.scoped_top_k(&query, 2, &|id: &str| id == "doc3" || id == "doc4");
    assert_eq!(scoped.len(), 2);
    assert_eq!(scoped[0].item_id, "doc3");
    assert_eq!(scoped[1].item_id, "doc4");
    assert!((scoped[0].impact - 500.0).abs() < 0.01, "doc3 ≈ 500, got {}", scoped[0].impact);
    assert!((scoped[1].impact - 300.0).abs() < 0.01, "doc4 ≈ 300, got {}", scoped[1].impact);
    // An all-admitting scope is the exhaustive scan.
    let all = index.scoped_top_k(&query, 4, &|_: &str| true);
    let scan = index.exhaustive_scan(&query, 4);
    assert_eq!(all.iter().map(|h| &h.item_id).collect::<Vec<_>>(), scan.iter().map(|h| &h.item_id).collect::<Vec<_>>());
    // Nothing admitted: nothing returned.
    assert!(index.scoped_top_k(&query, 2, &|_: &str| false).is_empty());
}

// MARK: — SPARSE-1: WAND and BMW top-2 match exhaustive scan

/// SPARSE-1: WAND and BMW top-2 match exhaustive scan on arbitrary SPLADE-style
/// weights. Expected: doc2(500.0) and doc3(500.0), doc2 first (smaller item_id).
#[test]
fn sparse1_wand_top_k_matches_exhaustive() {
    let index = make_index(
        vec![
            (0, vec![("doc1", 300), ("doc2", 100), ("doc4", 200)]),
            (1, vec![("doc2", 400), ("doc3", 500), ("doc4", 100)]),
            (2, vec![("doc1", 50),  ("doc3", 150)]),
        ],
        4,
    );
    let query = bm25_query(&[0, 1]);

    let wand = index.top_k(&query, 2, Algorithm::Wand);
    let bmw  = index.top_k(&query, 2, Algorithm::BlockMaxWand);
    let scan = index.exhaustive_scan(&query, 2);

    for (label, hits) in [("WAND", &wand), ("BMW", &bmw), ("exhaustive", &scan)] {
        assert_eq!(hits.len(), 2, "{label}: expected 2 results");
        assert_eq!(hits[0].item_id, "doc2", "{label}: doc2 must be first (tie-break)");
        assert_eq!(hits[1].item_id, "doc3", "{label}: doc3 must be second");
        // score = (100+400) / QUANT_SCALE = 500.0
        assert!(
            (hits[0].impact - 500.0).abs() < 0.01,
            "{label}: doc2 score ≈ 500, got {}",
            hits[0].impact
        );
        assert!(
            (hits[1].impact - 500.0).abs() < 0.01,
            "{label}: doc3 score ≈ 500, got {}",
            hits[1].impact
        );
    }

    let wand_ids: Vec<&str> = wand.iter().map(|h| h.item_id.as_str()).collect();
    let bmw_ids:  Vec<&str> = bmw.iter().map(|h| h.item_id.as_str()).collect();
    let scan_ids: Vec<&str> = scan.iter().map(|h| h.item_id.as_str()).collect();
    assert_eq!(wand_ids, scan_ids, "WAND must match exhaustive");
    assert_eq!(bmw_ids,  scan_ids, "BMW must match exhaustive");
}

// MARK: — SPARSE-2: tie-break k=1

/// SPARSE-2: same index, k=1. doc2 must win (tie-break by smaller item_id).
#[test]
fn sparse2_tie_break_k1() {
    let index = make_index(
        vec![
            (0, vec![("doc1", 300), ("doc2", 100), ("doc4", 200)]),
            (1, vec![("doc2", 400), ("doc3", 500), ("doc4", 100)]),
            (2, vec![("doc1", 50),  ("doc3", 150)]),
        ],
        4,
    );
    let query = bm25_query(&[0, 1]);

    for alg in [Algorithm::Wand, Algorithm::BlockMaxWand] {
        let hits = index.top_k(&query, 1, alg);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].item_id, "doc2", "doc2 must win k=1 tie");
    }
}

// MARK: — SPARSE-3: BM25 weighting + full flow

/// SPARSE-3: BM25 quantized impacts + correct top-2 from the full flow.
/// WAND / exhaustive must agree; doc1 (cat+dog) ranks first.
#[test]
fn sparse3_bm25_weighting_full_flow() {
    let params = BM25Parameters::new(1.2, 0.75);
    let mut term_freqs = TermFreqTable::new();

    let mut cat = HashMap::new();
    cat.insert("doc1".to_owned(), 2usize);
    cat.insert("doc2".to_owned(), 1);
    term_freqs.insert("cat".to_owned(), cat);

    let mut dog = HashMap::new();
    dog.insert("doc1".to_owned(), 1usize);
    dog.insert("doc3".to_owned(), 3);
    term_freqs.insert("dog".to_owned(), dog);

    let mut bird = HashMap::new();
    bird.insert("doc2".to_owned(), 1usize);
    bird.insert("doc3".to_owned(), 1);
    term_freqs.insert("bird".to_owned(), bird);

    let doc_lengths: HashMap<String, usize> = [
        ("doc1".to_owned(), 3usize),
        ("doc2".to_owned(), 2),
        ("doc3".to_owned(), 4),
    ]
    .into_iter()
    .collect();

    let (index, tm) = BM25Weighting::build(&term_freqs, &doc_lengths, params);
    let cat_id = *tm.get("cat").unwrap();
    let dog_id = *tm.get("dog").unwrap();
    let query = vec![(cat_id, QUANT_SCALE), (dog_id, QUANT_SCALE)];

    let wand = index.top_k(&query, 2, Algorithm::Wand);
    let scan = index.exhaustive_scan(&query, 2);

    let wand_ids: Vec<&str> = wand.iter().map(|h| h.item_id.as_str()).collect();
    let scan_ids: Vec<&str> = scan.iter().map(|h| h.item_id.as_str()).collect();
    assert_eq!(wand_ids, scan_ids, "WAND top-2 must match exhaustive for SPARSE-3");
    assert_eq!(wand_ids[0], "doc1", "doc1 (cat+dog) must rank first");
}

// MARK: — SPARSE-4: BMW == WAND == exhaustive, larger index

/// SPARSE-4: BMW == WAND == exhaustive on a 20-doc corpus across 3 terms.
#[test]
fn sparse4_bmw_wand_exhaustive_agree() {
    // Use zero-padded doc IDs so lexicographic sort matches document order.
    let docs: Vec<String> = (1..=20).map(|i| format!("doc{:02}", i)).collect();

    // term0: all 20 docs, impact decreasing from 200 by 5 steps.
    let term0: Vec<ImpactPosting> = docs
        .iter()
        .enumerate()
        .map(|(i, d)| ImpactPosting { item_id: d.clone(), impact: 200 - (i as i32) * 5 })
        .collect();

    // term1: docs 1–15 with increasing impact.
    let term1: Vec<ImpactPosting> = docs[0..15]
        .iter()
        .enumerate()
        .map(|(i, d)| ImpactPosting { item_id: d.clone(), impact: 50 + (i as i32) * 3 })
        .collect();

    // term2: docs 5–20 with flat impact.
    let term2: Vec<ImpactPosting> = docs[4..20]
        .iter()
        .map(|d| ImpactPosting { item_id: d.clone(), impact: 75 })
        .collect();

    let mut postings: HashMap<u32, Vec<ImpactPosting>> = HashMap::new();
    postings.insert(0, term0);
    postings.insert(1, term1);
    postings.insert(2, term2);
    let index = InvertedIndex::new(postings, 20);

    let query = vec![(0u32, 100i32), (1u32, 80i32), (2u32, 120i32)];
    let k = 5;

    let wand = index.top_k(&query, k, Algorithm::Wand);
    let bmw  = index.top_k(&query, k, Algorithm::BlockMaxWand);
    let scan = index.exhaustive_scan(&query, k);

    assert_eq!(wand.len(), k, "WAND must return k results");
    assert_eq!(bmw.len(),  k, "BMW must return k results");
    assert_eq!(scan.len(), k, "Exhaustive must return k results");

    let wand_ids: Vec<&str> = wand.iter().map(|h| h.item_id.as_str()).collect();
    let bmw_ids:  Vec<&str> = bmw.iter().map(|h| h.item_id.as_str()).collect();
    let scan_ids: Vec<&str> = scan.iter().map(|h| h.item_id.as_str()).collect();

    assert_eq!(wand_ids, scan_ids, "WAND must match exhaustive");
    assert_eq!(bmw_ids,  scan_ids, "BMW must match exhaustive");

    for i in 0..k {
        let diff = (wand[i].impact - scan[i].impact).abs();
        assert!(
            diff < 0.01,
            "Score mismatch at rank {}: WAND={}, scan={}",
            i, wand[i].impact, scan[i].impact
        );
    }
}

// MARK: — SPARSE-5: BMW block skip must not strand a list past a live candidate

#[test]
fn sparse5_bmw_block_skip_keeps_every_contribution() {
    let (index, query) = block_skip_corpus();
    let k = 10;
    let scan = index.exhaustive_scan(&query, k);
    let bmw = index.top_k(&query, k, Algorithm::BlockMaxWand);
    let wand = index.top_k(&query, k, Algorithm::Wand);
    let key = |hits: &[corpus_kit::SparseHit]| -> Vec<(String, i64)> {
        hits.iter().map(|h| (h.item_id.clone(), (h.impact * QUANT_SCALE as f32).round() as i64)).collect()
    };
    assert_eq!(key(&wand), key(&scan), "WAND must equal the exhaustive oracle");
    assert_eq!(key(&bmw), key(&scan), "BMW must equal the exhaustive oracle (ids and scores)");
}
