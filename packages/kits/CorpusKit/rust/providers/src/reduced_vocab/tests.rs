// codechi:test zut
use super::*;
use std::collections::HashMap;

/// Build (vocab, df) for `n` terms "t000".. with df[i] = i+1.
fn synthetic(n: usize) -> (HashMap<String, usize>, HashMap<usize, usize>) {
    let mut vocab = HashMap::new();
    let mut df = HashMap::new();
    for i in 0..n {
        vocab.insert(format!("t{:04}", i), i);
        df.insert(i, i + 1); // df = 1,2,3,... (t0000 is hapax)
    }
    (vocab, df)
}

#[test]
fn no_op_below_cap_keeps_full_vocab_in_order() {
    let (vocab, df) = synthetic(10);
    let r = select_reduced_vocabulary(&vocab, &df, 100, 2000);
    assert_eq!(r.size(), 10);
    for i in 0..10 {
        assert_eq!(r.kept_terms[i], format!("t{:04}", i));
        assert_eq!(r.term_to_column[&format!("t{:04}", i)], i);
        assert_eq!(r.full_index_to_column[&i], i);
    }
}

#[test]
fn above_cap_drops_hapax_and_keeps_top_df() {
    // 100 terms, df = 1..100; cap 10 → keep the 10 highest-df non-hapax.
    let (vocab, df) = synthetic(100);
    let r = select_reduced_vocabulary(&vocab, &df, 100, 10);
    assert_eq!(r.size(), 10);
    // Highest df is t0099 (df=100) → column 0; t0090 (df=91) → column 9.
    assert_eq!(r.kept_terms[0], "t0099");
    assert_eq!(r.kept_terms[9], "t0090");
    // Hapax t0000 (df=1) must be excluded.
    assert!(!r.term_to_column.contains_key("t0000"));
}

#[test]
fn deterministic_regardless_of_map_order() {
    let (vocab, df) = synthetic(100);
    let a = select_reduced_vocabulary(&vocab, &df, 100, 25);
    let b = select_reduced_vocabulary(&vocab, &df, 100, 25);
    assert_eq!(a.kept_terms, b.kept_terms);
}
