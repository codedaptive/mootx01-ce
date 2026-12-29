// codechi:test zit
use super::*;

/// The canonical 5-doc mini-corpus shared by LSA and this test.
fn canonical_corpus() -> Vec<&'static str> {
    vec![
        "car engine drive road vehicle",
        "vehicle road transport car fuel",
        "engine fuel combustion power car",
        "dog bark run fetch animal",
        "animal run cat dog pet",
    ]
}

#[test]
fn vocab_encounter_order_is_deterministic() {
    // Two identical training runs must produce identical vocabs.
    let mut a = TermDocumentCounts::new();
    let mut b = TermDocumentCounts::new();
    for doc in canonical_corpus() {
        a.add_document(doc);
        b.add_document(doc);
    }
    // Same terms, same indices — maps are equal.
    assert_eq!(a.vocab, b.vocab, "vocab must be identical for identical training sequence");
}

#[test]
fn document_count_matches_non_empty_docs() {
    let mut tdc = TermDocumentCounts::new();
    for doc in canonical_corpus() {
        tdc.add_document(doc);
    }
    assert_eq!(tdc.document_count(), 5);
}

#[test]
fn empty_document_is_not_recorded() {
    let mut tdc = TermDocumentCounts::new();
    tdc.add_document("");
    tdc.add_document("   ");
    assert_eq!(tdc.document_count(), 0, "empty-tokenizing docs must not be recorded");
    assert_eq!(tdc.vocabulary_size(), 0);
}

#[test]
fn tf_counts_accumulate_correctly() {
    // "car" appears 3 times in doc 0 after tokenization of the corpus.
    // Verify the count at the vocab index for "car".
    let mut tdc = TermDocumentCounts::new();
    tdc.add_document("car car car");
    let car_idx = tdc.vocab["car"];
    assert_eq!(tdc.tf_counts[0][&car_idx], 3);
}

#[test]
fn df_counts_count_documents_not_occurrences() {
    // "car" appears in doc 0 twice and doc 1 once — df should be 2.
    let mut tdc = TermDocumentCounts::new();
    tdc.add_document("car car");
    tdc.add_document("car dog");
    let car_idx = tdc.vocab["car"];
    assert_eq!(
        tdc.df_counts[&car_idx], 2,
        "df_counts counts documents, not occurrences"
    );
}

#[test]
fn vocab_indices_are_contiguous_from_zero() {
    let mut tdc = TermDocumentCounts::new();
    for doc in canonical_corpus() {
        tdc.add_document(doc);
    }
    let n = tdc.vocabulary_size();
    // Every index in 0..n must appear exactly once.
    let mut seen = vec![false; n];
    for &idx in tdc.vocab.values() {
        assert!(idx < n, "vocab index out of range");
        seen[idx] = true;
    }
    assert!(seen.iter().all(|&v| v), "vocab indices must be contiguous from 0");
}

#[test]
fn first_term_encounter_order_matches_across_runs() {
    // The index of "car" must equal the index of "car" in a separate run
    // over the same corpus (encounter order is stable).
    let mut a = TermDocumentCounts::new();
    let mut b = TermDocumentCounts::new();
    for doc in canonical_corpus() {
        a.add_document(doc);
        b.add_document(doc);
    }
    // All terms in a must have the same index in b.
    for (term, &idx_a) in &a.vocab {
        let idx_b = b.vocab.get(term).copied().expect("term should be in b");
        assert_eq!(idx_a, idx_b, "term '{}' has different index between runs", term);
    }
}
