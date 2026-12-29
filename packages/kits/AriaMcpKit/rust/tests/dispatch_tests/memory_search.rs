// codechi:test rit
//! moot_memory_search: query, scoring and filter arguments.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success, selected_data};
use super::support::file_one_memory;

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::{JSONRPCErrorCode, JsonValue};

#[test]
fn memory_search_over_filed_memory_finds_it() {
    // _bare: controlled estate — the search-count assertion counts only this
    // memory, not the 7 seeded AI_Charter_Hint drawers a full provision adds.
    let registry = EstateRegistry::new_inmemory_bare();
    file_one_memory(&registry, "unique-phrase-for-search-test", "lab/notes");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_memory_search",
        &args!["query" => "unique-phrase-for-search-test"],
    )
    .expect("memory_search must not throw");
    assert!(is_success(&result));
    assert!(
        selected_data(&result)["results"].as_array().is_some_and(|rows| rows.len() == 1),
        "should find the filed memory; got: {result:?}"
    );
}

#[test]
fn memory_search_missing_query_returns_invalid_params() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let err = session.call("moot_memory_search", &args![])
        .expect_err("missing query must produce transport fault");
    assert_eq!(err.code, JSONRPCErrorCode::INVALID_PARAMS);
}

// moot_memory_search honors the `scoring` argument.
//
// `moot_memory_search` routes through `recall_scored` with mode=unionBest. Verifies:
//   1. The tool succeeds with scoring="rrf".
//   2. The tool succeeds with scoring="matrixAware".
//   3. The tool succeeds with the default scoring (no arg).
//   4. Each result row carries a numeric `score` field.
//
// Without CorpusKit/SynapseKit registration (the test estate is locus-only),
// all three paths fall back to rank-normalised locus scoring, producing
// valid results. The structured `score` field proves the recall_scored path
// ran; plain recall and substring search do not emit scores.
#[test]
fn memory_search_with_scoring_arg_rrf_succeeds() {
    // _bare: controlled estate — the search-count assertion counts only this
    // memory, not the 7 seeded AI_Charter_Hint drawers a full provision adds.
    let registry = EstateRegistry::new_inmemory_bare();
    file_one_memory(&registry, "scoring-arg-rrf-test content", "lab/notes");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_memory_search",
        &args!["query" => "scoring-arg-rrf-test", "scoring" => "rrf"],
    )
    .expect("memory_search with scoring=rrf must not throw");
    assert!(is_success(&result), "scoring=rrf must succeed; got: {result:?}");
    // recall_scored always returns at least one hit (the locus fallback).
    assert!(
        selected_data(&result)["results"].as_array().is_some_and(|rows| rows.len() == 1),
        "must find the filed memory; got: {result:?}"
    );
    // The scored path is proven by the row's structured `score` field, not by
    // per-row score text.
    assert!(
        selected_data(&result)["results"][0]["score"].is_number(),
        "scored recall must carry a structured score field; got: {result:?}"
    );
}

#[test]
fn memory_search_with_scoring_arg_matrix_aware_succeeds() {
    // _bare: controlled estate — the search-count assertion counts only this
    // memory, not the 7 seeded AI_Charter_Hint drawers a full provision adds.
    let registry = EstateRegistry::new_inmemory_bare();
    file_one_memory(&registry, "scoring-arg-matrixAware-test content", "lab/notes");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_memory_search",
        &args!["query" => "scoring-arg-matrixAware-test", "scoring" => "matrixAware"],
    )
    .expect("memory_search with scoring=matrixAware must not throw");
    assert!(is_success(&result), "scoring=matrixAware must succeed; got: {result:?}");
    assert!(
        selected_data(&result)["results"].as_array().is_some_and(|rows| rows.len() == 1),
        "must find the filed memory; got: {result:?}"
    );
    // The scored path is proven by the S1 row's structured `score` field.
    assert!(
        selected_data(&result)["results"][0]["score"].is_number(),
        "scored recall must carry a structured score field; got: {result:?}"
    );
}

// `scoring=discriminative` is accepted as a known value and succeeds end-to-end.
//
// Without a corpus the discrimination factor is 1.0 → identical to rrf in score
// magnitude; the important assertion is that the tool does NOT return an error.
#[test]
fn memory_search_with_scoring_arg_discriminative_succeeds() {
    let registry = EstateRegistry::new_inmemory_bare();
    file_one_memory(&registry, "scoring-arg-discriminative-test content", "lab/notes");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_memory_search",
        &args!["query" => "scoring-arg-discriminative-test", "scoring" => "discriminative"],
    )
    .expect("memory_search with scoring=discriminative must not throw");
    assert!(is_success(&result), "scoring=discriminative must succeed; got: {result:?}");
    assert!(
        selected_data(&result)["results"].as_array().is_some_and(|rows| rows.len() == 1),
        "must find the filed memory; got: {result:?}"
    );
    assert!(
        selected_data(&result)["results"][0]["score"].is_number(),
        "scored recall must carry a structured score field; got: {result:?}"
    );
}

// An unknown `scoring` fails closed; it is never coerced to matrixAware.
//
// FORCE-TEST. Injects an unknown non-empty scoring string and asserts the tool
// returns INVALID_PARAMS rather than silently running matrixAware. A silent
// fallback would run a different scoring mode than the caller asked for and
// hide the typo. Mirrors memory_search_unknown_ordering_returns_invalid_params.
#[test]
fn memory_search_unknown_scoring_returns_invalid_params() {
    let registry = EstateRegistry::new_inmemory();
    file_one_memory(&registry, "unknown-scoring-test content", "lab/notes");
    let session = SelectedV2Session::new(registry);

    let err = session.call(
        "moot_memory_search",
        &args!["query" => "unknown-scoring-test", "scoring" => "magicScore"],
    )
    .expect_err("unknown scoring must produce a transport fault");
    assert_eq!(
        err.code,
        JSONRPCErrorCode::INVALID_PARAMS,
        "unknown scoring must be INVALID_PARAMS; got code {}",
        err.code
    );
}

#[test]
fn memory_search_null_scoring_returns_invalid_params() {
    let registry = EstateRegistry::new_inmemory();
    let mut args = args!["query" => "null-scoring-test"];
    args.insert("scoring".to_string(), JsonValue::Null);
    let session = SelectedV2Session::new(registry);

    let err = session.call(
        "moot_memory_search",
        &args,
    )
    .expect_err("scoring:null must produce a transport fault");
    assert_eq!(err.code, JSONRPCErrorCode::INVALID_PARAMS);
}

#[test]
fn memory_search_null_filter_returns_invalid_params() {
    let registry = EstateRegistry::new_inmemory();
    let mut args = args!["query" => "null-filter-test"];
    args.insert("filter".to_string(), JsonValue::Null);
    let session = SelectedV2Session::new(registry);

    let err = session.call(
        "moot_memory_search",
        &args,
    )
    .expect_err("filter:null must produce a transport fault");
    assert_eq!(err.code, JSONRPCErrorCode::INVALID_PARAMS);
}

// Control: a known scoring string still succeeds.
#[test]
fn memory_search_known_scoring_raw_succeeds() {
    let registry = EstateRegistry::new_inmemory();
    file_one_memory(&registry, "known-scoring-raw-test content", "lab/notes");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_memory_search",
        &args!["query" => "known-scoring-raw-test", "scoring" => "raw"],
    )
    .expect("scoring=raw must not throw");
    assert!(is_success(&result), "scoring=raw must succeed; got: {result:?}");
}

// Control: absent scoring keeps the documented default (matrixAware) and
// succeeds; only an unknown non-empty string errors.
#[test]
fn memory_search_absent_scoring_defaults_and_succeeds() {
    let registry = EstateRegistry::new_inmemory();
    file_one_memory(&registry, "absent-scoring-test content", "lab/notes");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_memory_search",
        &args!["query" => "absent-scoring-test"],
    )
    .expect("absent scoring must default to matrixAware and not throw");
    assert!(is_success(&result), "absent scoring must succeed; got: {result:?}");
}
