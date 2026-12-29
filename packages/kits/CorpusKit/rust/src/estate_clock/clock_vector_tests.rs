// codechi:test rit
// clock_vector_tests.rs: the shared chunk-clock vector tests: decoder strictness, seed selection and stamp sequences.

use super::test_support::{clock, decode_vectors, probe};
use super::*;
use std::collections::HashSet;

#[test]
fn malformed_clock_vectors_are_rejected() {
    let malformed_cases = [
        r#"{"name":"missing-expectation","sends":[1000]}"#,
        r#"{"name":"missing-input","expected":[[1000,0,1]]}"#,
        r#"{"name":"empty-input","sends":[],"expected":[[1000,0,1]]}"#,
        r#"{"name":"zero-repeat","send_repeat":{"now":1000,"count":0},"expected_tail":[[1000,0,1]]}"#,
        r#"{"name":"negative-repeat","send_repeat":{"now":1000,"count":-1},"expected_tail":[[1000,0,1]]}"#,
        r#"{"name":"both-inputs","sends":[1000],"send_repeat":{"now":1000,"count":1},"expected":[[1000,0,1]]}"#,
        r#"{"name":"empty-expected","sends":[1000],"expected":[]}"#,
        r#"{"name":"empty-tail","sends":[1000],"expected_tail":[]}"#,
        r#"{"name":"long-tail","sends":[1000],"expected_tail":[[1000,0,1],[1000,1,1]]}"#,
        r#"{"name":"wrong-count","sends":[1000,1000],"expected":[[1000,0,1]]}"#,
        r#"{"name":"short-triple","sends":[1000],"expected":[[1000,0]]}"#,
        r#"{"name":"wrong-node","sends":[1000],"expected":[[1000,0,2]]}"#,
        r#"{"name":"misspelled-key","sends":[1000],"expected":[[1000,0,1]],"expectd":[[1000,0,1]]}"#,
        r#"{"name":"bad-seed-key","seed":{"physical":1000,"logical":0,"logcal":0},"sends":[1000],"expected":[[1000,1,1]]}"#,
        r#"{"name":"bad-repeat-key","send_repeat":{"now":1000,"count":1,"cout":1},"expected_tail":[[1000,0,1]]}"#,
        r#"{"name":"negative-seed","seed":{"physical":-1,"logical":0},"sends":[1000],"expected":[[1000,0,1]]}"#,
        r#"{"name":"overflow-logical","sends":[1000],"expected":[[1000,65536,1]]}"#,
        r#"{"name":"null-expectation","sends":[1000],"expected":null}"#,
        r#"{"name":"","sends":[1000],"expected":[[1000,0,1]]}"#,
        r#"{"name":"negative-seed-logical","seed":{"physical":1000,"logical":-1},"sends":[1000],"expected":[[1000,1,1]]}"#,
        r#"{"name":"refusal-with-stamps","sends":[1000],"expected":[[1000,0,1]],"expected_refusal":"counter_exhausted"}"#,
        r#"{"name":"refusal-with-tail","sends":[1000],"expected":[],"expected_tail":[[1000,0,1]],"expected_refusal":"counter_exhausted"}"#,
        r#"{"name":"refusal-without-expected","sends":[1000],"expected_refusal":"counter_exhausted"}"#,
        r#"{"name":"unknown-refusal","sends":[1000],"expected":[],"expected_refusal":"overflow"}"#,
        r#"{"name":"null-refusal","sends":[1000],"expected":[],"expected_refusal":null}"#,
    ];
    let head = r#"{"schema":"chunk_clock_vectors_v2","description":"test","node_id":1,"max_logical":65535"#;
    let valid_case = r#"{"name":"valid","sends":[1000],"expected":[[1000,0,1]]}"#;
    let valid_refusal = r#"{"name":"valid-refusal","sends":[1000],"expected":[],"expected_refusal":"counter_exhausted"}"#;
    let valid_seed = r#"{"name":"valid","rows":[[1000,0]],"expected":[1000,0]}"#;
    let document = |cases: &str, seeds: &str| format!(r#"{head},"cases":[{cases}],"seed_selection":[{seeds}]}}"#);
    assert!(decode_vectors(&document(valid_case, valid_seed)).is_ok(), "rejected a valid document");
    assert!(decode_vectors(&document(valid_refusal, valid_seed)).is_ok(), "rejected a valid refusal case");
    for case in malformed_cases {
        assert!(decode_vectors(&document(case, valid_seed)).is_err(), "accepted malformed case: {case}");
    }
    assert!(decode_vectors(&document("", valid_seed)).is_err(), "accepted empty cases");
    let malformed_seeds = [
        "",
        r#"{"name":"missing-expectation","rows":[[1000,0]]}"#,
        r#"{"name":"missing-rows","expected":null}"#,
        r#"{"name":"short-row","rows":[[1000]],"expected":null}"#,
        r#"{"name":"long-row","rows":[[1000,0,1]],"expected":[1000,0]}"#,
        r#"{"name":"row-logical-beyond-int32","rows":[[1000,4294967296]],"expected":[1000,65535]}"#,
        r#"{"name":"short-expected","rows":[[1000,0]],"expected":[1000]}"#,
        r#"{"name":"wide-expected","rows":[[1000,0]],"expected":[1000,0,1]}"#,
        r#"{"name":"negative-expected","rows":[[1000,0]],"expected":[-1,0]}"#,
        r#"{"name":"negative-logical-expected","rows":[[1000,0]],"expected":[1000,-1]}"#,
        r#"{"name":"logical-beyond-int32-expected","rows":[[1000,0]],"expected":[1000,2147483648]}"#,
        r#"{"name":"misspelled-key","rows":[[1000,0]],"expected":[1000,0],"expectd":null}"#,
        r#"{"name":"","rows":[[1000,0]],"expected":[1000,0]}"#,
    ];
    for seeds in malformed_seeds {
        assert!(decode_vectors(&document(valid_case, seeds)).is_err(), "accepted malformed seed case: {seeds}");
    }
    let unknown_root = format!(r#"{head},"cases":[{valid_case}],"seed_selection":[{valid_seed}],"casez":[]}}"#);
    assert!(decode_vectors(&unknown_root).is_err(), "accepted misspelled root key");
}

#[test]
fn shared_seed_selection_vectors() {
    let vectors = decode_vectors(include_str!("../../../Tests/SharedVectors/chunk_clock_vectors.json")).unwrap();
    for case in vectors.seed_selection {
        assert_eq!(select_chunk_seed(case.rows), case.expected, "{}", case.name);
    }
}

#[test]
fn shared_chunk_clock_vectors() {
    let vectors = decode_vectors(include_str!("../../../Tests/SharedVectors/chunk_clock_vectors.json")).unwrap();
    // Stamp clones of one probe; content addressing is not part of the clock vectors.
    let unstamped = probe();
    for case in vectors.cases {
        let clock = clock();
        clock.install_seed(case.seed.map(|s| HLC::new(s.physical, s.logical, 1))).unwrap();
        for instant in case.empty_calls { clock.stamp_chunks(&mut [], instant).unwrap(); }
        let mut sends = case.sends.unwrap_or_default();
        if let Some(repeat) = case.send_repeat { sends.extend(std::iter::repeat_n(repeat.now, repeat.count)); }
        if case.expected_refusal.is_some() {
            // The first send is refused with nothing committed, so an identical second call is
            // refused the same way. A refused chunk keeps its unstamped value.
            for attempt in 0..2 {
                let mut chunks = [unstamped.clone()];
                assert!(
                    matches!(clock.stamp_chunks(&mut chunks, sends[0]), Err(CorpusKitError::CounterExhausted)),
                    "{}: send {attempt} must be refused with CounterExhausted", case.name
                );
                assert_eq!(chunks[0].hlc, probe().hlc, "{}: a refused chunk stays unstamped", case.name);
            }
            continue;
        }
        let mut triples = Vec::new();
        let mut packed = HashSet::new();
        for instant in sends {
            let mut chunks = [unstamped.clone()];
            clock.stamp_chunks(&mut chunks, instant).unwrap();
            let h = chunks[0].hlc;
            triples.push([h.physical_time, i64::from(h.logical_count), i64::from(h.node_id)]);
            if case.all_packed_distinct { assert!(packed.insert(h.packed()), "{}: duplicate packed stamp", case.name); }
        }
        if let Some(expected) = case.expected { assert_eq!(triples, expected, "{}", case.name); }
        if let Some(tail) = case.expected_tail { assert_eq!(&triples[triples.len() - tail.len()..], tail, "{}", case.name); }
    }
}
