// codechi:test zit
// tests.rs: unit tests of BM25 quantization and weighting.

use super::*;

/// Round-half-to-even: 0.5 → 0 (nearest even), 1.5 → 2, 2.5 → 2, 3.5 → 4.
#[test]
fn quantize_round_half_even() {
    assert_eq!(quantize_impact(0.0), 0);
    assert_eq!(quantize_impact(1.0), 100);
    assert_eq!(quantize_impact(0.005), 0,   "0.5 → nearest even 0");
    assert_eq!(quantize_impact(0.015), 2,   "1.5 → nearest even 2");
    assert_eq!(quantize_impact(0.025), 2,   "2.5 → nearest even 2");
    assert_eq!(quantize_impact(0.035), 4,   "3.5 → nearest even 4");
    // Negative
    assert_eq!(quantize_impact(-0.005), 0,  "-0.5 → nearest even 0");
}

#[test]
fn quantize_non_finite_impact() {
    for (value, expected) in [
        (f64::NAN, 0),
        (f64::INFINITY, i32::MAX),
        (f64::NEG_INFINITY, i32::MIN),
    ] {
        assert_eq!(quantize_impact(value), expected, "{value}");
    }
}

#[test]
fn impact_with_nan_inputs() {
    for (k1, b, avgdl) in [(f64::NAN, 0.75, 1.0), (1.5, f64::NAN, 1.0), (1.5, 0.75, f64::NAN)] {
        assert_eq!(BM25Weighting::impact(1, 1, 1.0, avgdl, BM25Parameters::new(k1, b)), 0, "{k1} {b} {avgdl}");
    }
}

#[test]
fn build_empty_returns_empty_index() {
    let (index, mapping) = BM25Weighting::build(&HashMap::new(), &HashMap::new(), BM25Parameters::default());
    assert!(mapping.is_empty());
    let hits = index.top_k(&[(0u32, 100i32)], 5, crate::engine::inverted_index::Algorithm::Wand);
    assert!(hits.is_empty());
}

/// BM25 quantization matches expected impacts.
#[test]
fn sparse3_bm25_quantization() {
    let params = BM25Parameters::new(1.2, 0.75);
    let mut term_freqs = TermFreqTable::new();
    // cat: doc1=2, doc2=1
    let mut cat = HashMap::new(); cat.insert("doc1".to_owned(), 2); cat.insert("doc2".to_owned(), 1);
    term_freqs.insert("cat".to_owned(), cat);
    // dog: doc1=1, doc3=3
    let mut dog = HashMap::new(); dog.insert("doc1".to_owned(), 1); dog.insert("doc3".to_owned(), 3);
    term_freqs.insert("dog".to_owned(), dog);
    // bird: doc2=1, doc3=1
    let mut bird = HashMap::new(); bird.insert("doc2".to_owned(), 1); bird.insert("doc3".to_owned(), 1);
    term_freqs.insert("bird".to_owned(), bird);

    let doc_lengths: HashMap<String, usize> = [
        ("doc1".to_owned(), 3usize), ("doc2".to_owned(), 2), ("doc3".to_owned(), 4)
    ].into_iter().collect();

    let (index, term_mapping) = BM25Weighting::build(&term_freqs, &doc_lengths, params);

    let cat_id = *term_mapping.get("cat").expect("cat in mapping");
    let dog_id = *term_mapping.get("dog").expect("dog in mapping");
    let query = vec![(cat_id, QUANT_SCALE), (dog_id, QUANT_SCALE)];

    // Exhaustive scan for all 3 docs.
    let all3 = index.exhaustive_scan(&query, 3);
    let by_id: HashMap<&str, f32> = all3.iter().map(|h| (h.item_id.as_str(), h.impact)).collect();

    let doc1 = by_id["doc1"];
    let doc2 = by_id.get("doc2").copied().unwrap_or(0.0);
    let doc3 = by_id["doc3"];

    // doc1 has both cat+dog → must rank first.
    assert!(doc1 > doc3, "doc1 (cat+dog) must outscore doc3 (dog only), got doc1={doc1}, doc3={doc3}");
    assert!(doc1 > doc2, "doc1 (cat+dog) must outscore doc2 (cat only), got doc1={doc1}, doc2={doc2}");
    // doc3 has high TF for dog (3) → must outrank doc2.
    assert!(doc3 > doc2, "doc3 (dog×3) must outscore doc2 (cat×1), got doc3={doc3}, doc2={doc2}");

    // Top-2: WAND must agree with exhaustive.
    let wand_top2 = index.top_k(&query, 2, crate::engine::inverted_index::Algorithm::Wand);
    let bmw_top2  = index.top_k(&query, 2, crate::engine::inverted_index::Algorithm::BlockMaxWand);
    let scan_top2 = index.exhaustive_scan(&query, 2);

    let wand_ids: Vec<&str> = wand_top2.iter().map(|h| h.item_id.as_str()).collect();
    let bmw_ids:  Vec<&str> = bmw_top2.iter().map(|h| h.item_id.as_str()).collect();
    let scan_ids: Vec<&str> = scan_top2.iter().map(|h| h.item_id.as_str()).collect();

    assert_eq!(wand_ids, scan_ids, "WAND top-2 must match exhaustive");
    assert_eq!(bmw_ids,  scan_ids, "BMW top-2 must match exhaustive");
    assert_eq!(wand_ids[0], "doc1", "doc1 must rank first");
}

#[test]
fn query_pairs_deduplicates_terms() {
    let mut mapping = HashMap::new();
    mapping.insert("cat".to_owned(), 0u32);
    mapping.insert("dog".to_owned(), 1u32);
    let pairs = BM25Weighting::query_pairs(
        &["cat".to_owned(), "dog".to_owned(), "cat".to_owned()],
        &mapping,
    );
    // "cat" appears twice in query but should only produce one pair.
    assert_eq!(pairs.len(), 2);
    let ids: Vec<u32> = pairs.iter().map(|(id, _)| *id).collect();
    assert!(ids.contains(&0));
    assert!(ids.contains(&1));
}
