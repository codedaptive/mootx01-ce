// codechi:test rit
// lookup_conformance_test.rs — EideticLib Rust cross-language conformance gate.
//
// Reads Tests/SharedVectors/lookup_vectors.json (schema_version 2) and asserts
// that Rust eidetic_lib::lookup produces the expected FDC code and Wikidata Q-ID
// for every vector, as well as the FDC data-version stamp.
//
// Both ports must pass 100% against the same fixture file before merge.
// Any divergence is a parity violation.

use eidetic_lib::lookup;
use lattice_lib::Fdc;
use serde::Deserialize;

// MARK: - Vector schema

#[derive(Deserialize)]
struct LookupVectorFile {
    schema_version: String,
    vectors: Vec<LookupVector>,
}

#[derive(Deserialize)]
struct LookupVector {
    id: String,
    input: String,
    /// Expected FDC code. Empty only for empty or whitespace-only input;
    /// non-empty input with no specific match expects the root code "000".
    expected_code: String,
    /// Expected Wikidata Q-ID, or None.
    expected_qid: Option<String>,
}

// MARK: - Load fixture

fn load_vectors() -> LookupVectorFile {
    // The fixture is at Tests/SharedVectors/lookup_vectors.json relative to
    // the EideticLib package root. This integration test file is at
    // rust/tests/lookup_conformance_test.rs, so the path walks up two
    // directories (tests/ → rust/ → package root) then into SharedVectors/.
    const FIXTURE: &[u8] = include_bytes!(
        "../../Tests/SharedVectors/lookup_vectors.json"
    );
    serde_json::from_slice(FIXTURE).expect("lookup_vectors.json must parse")
}

// MARK: - Conformance tests

#[test]
fn schema_version() {
    let file = load_vectors();
    // `expected_code` holds an FDC code; the file is schema 2.
    assert_eq!(
        file.schema_version, "2",
        "lookup_vectors.json must be schema_version 2"
    );
    assert!(
        !file.vectors.is_empty(),
        "lookup_vectors.json must contain at least one vector"
    );
}

// slow: end-to-end product validation (FDC build)
#[test]
fn all_vectors_match_code() {
    let file = load_vectors();
    let _guard = crate::serial::global_lock();
    let mut failures: Vec<String> = Vec::new();
    let mut version_failures: Vec<String> = Vec::new();

    for v in &file.vectors {
        let anchor = lookup(&v.input);
        if anchor.code != v.expected_code {
            failures.push(format!(
                "{}: input={:?} expected_code={:?} got={:?}",
                v.id, v.input, v.expected_code, anchor.code
            ));
        }
        if anchor.data_version != Fdc::data_version() {
            version_failures.push(format!(
                "{}: expected data_version={:?} got={:?}",
                v.id, Fdc::data_version(), anchor.data_version
            ));
        }
    }

    if !failures.is_empty() {
        let report = failures.join("\n");
        panic!(
            "Lookup conformance FAILED: {}/{} vectors diverge:\n{}",
            failures.len(),
            file.vectors.len(),
            report
        );
    }
    assert!(
        version_failures.is_empty(),
        "Lookup data-version conformance FAILED:\n{}",
        version_failures.join("\n")
    );
}

// slow: end-to-end product validation (FDC build)
#[test]
fn all_vectors_match_qid() {
    let file = load_vectors();
    let _guard = crate::serial::global_lock();
    let mut failures: Vec<String> = Vec::new();

    for v in &file.vectors {
        let anchor = lookup(&v.input);
        if anchor.wikidata_qid != v.expected_qid {
            failures.push(format!(
                "{}: input={:?} expected_qid={:?} got={:?}",
                v.id, v.input, v.expected_qid, anchor.wikidata_qid
            ));
        }
    }

    if !failures.is_empty() {
        let report = failures.join("\n");
        panic!(
            "Lookup Q-ID conformance FAILED: {}/{} vectors diverge:\n{}",
            failures.len(),
            file.vectors.len(),
            report
        );
    }
}
