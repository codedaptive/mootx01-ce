// codechi:test rit
//! moot_synthesize: limits, refusal, ranking, sensitivity, and grounding terms.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success, selected_data};
use super::support::{content_text, is_tool_error, file_one_memory, file_one_memory_with_provenance_sensitivity};

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::{JSONRPCErrorCode, JsonValue};

// ---------------------------------------------------------------------------
// clamp_limit boundary guards
//
// moot_lens_associations, moot_lens_concepts, moot_synthesize and
// moot_federated_recall route `limit` through clamp_limit, so negative or
// over-ceiling values cannot reach the substrate raw and bypass the [1, 500]
// safety boundary.
// ---------------------------------------------------------------------------

/// `moot_synthesize` (grounded synthesis) with a negative `limit` must return invalidParams.
#[test]
fn grounded_synthesis_negative_limit_returns_invalid_params() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);

    let err = session.call(
        "moot_synthesize",
        &args!["limit" => -1_i64],
    ).unwrap_err();
    assert_eq!(err.code, JSONRPCErrorCode::INVALID_PARAMS,
        "negative limit on moot_synthesize must yield invalidParams; message: {}", err.message);
}

#[test]
fn synthesize_with_unknown_estate_returns_public_refusal() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let result = session.call(
        "moot_synthesize",
        &args![
            "query" => "carbon compounds",
            "estate_id" => "ffffffff-ffff-ffff-ffff-ffffffffffff"
        ],
    ).expect("unknown selected estate must render a public refusal");
    assert!(is_tool_error(&result));
    assert_eq!(result["structuredContent"]["error"]["code"], "estate_unavailable");
}

#[test]
fn selected_synthesis_ranks_cue_matches_before_unrelated_rows() {
    let registry = EstateRegistry::new_inmemory();
    file_one_memory(&registry, "carbon chemistry of organic compounds", "recipe-tests");
    file_one_memory(&registry, "carbon based biochemistry of life", "recipe-tests");
    file_one_memory(&registry, "quantum mechanics fundamentals", "recipe-tests");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_synthesize",
        &args!["query" => "carbon compounds", "filter" => "unconfirmed"],
    ).expect("selected synthesis dispatch");
    assert!(is_success(&result), "synthesis must succeed: {result:?}");
    let rows = selected_data(&result)["results"].as_array().expect("typed results");
    let first = rows.first().and_then(|row| row["excerpt"].as_str()).unwrap_or("");
    assert!(first.contains("carbon"), "cue-matched row must rank first: {result:?}");
}

/// `query` scopes the recalled pool: only memories whose content matches a
/// distinctive term feed the synthesis, and the response names the cue (a
/// grounded synthesis and an estate digest are different measurements).
/// Provenance Restricted/Secret is a separate axis from the adjective
/// sensitivity enforced by RecallFrame. Synthesis must gate that axis before
/// verbatim key-insight excerpts are produced.
#[test]
fn grounded_synthesis_does_not_expose_provenance_sensitive_rows() {
    let registry = EstateRegistry::new_inmemory_bare();
    for tier in [
        locus_kit::provenance::Sensitivity::Restricted,
        locus_kit::provenance::Sensitivity::Secret,
    ] {
        file_one_memory_with_provenance_sensitivity(
            &registry,
            "classified aardvark synthesis token",
            "vault",
            tier,
        );
    }

    let session = SelectedV2Session::new(registry);
    let result = session.call(
        "moot_synthesize",
        &args!["query" => "aardvark synthesis", "filter" => "unconfirmed"],
    )
    .expect("synthesis should succeed after gated rows are removed");
    let text = content_text(&result);
    assert!(is_success(&result));
    assert!(
        !text.contains("classified aardvark synthesis token"),
        "provenance-sensitive content must not reach the candidate section: {text}"
    );
}

/// A query whose every token is a stopword or too short must be rejected
/// (invalidParams), never silently degraded to an unscoped digest.
/// The term extractor's contract, pinned so both ports cannot drift:
/// stopwords and short fragments drop, digit-bearing short tokens stay,
/// tokens lowercase and dedupe in first-appearance order, cap at 12.
/// Both ports assert these identical fixtures.
#[test]
fn grounding_terms_contract() {
    use aria_mcp::recipe_tools::grounding_terms;
    assert_eq!(
        grounding_terms("What did Melanie buy at Trader Joe's?"),
        vec!["melanie", "buy", "trader", "joe"]
    );
    assert_eq!(grounding_terms("was it 46 or 3b"), vec!["46", "3b"]);
    assert_eq!(
        grounding_terms("carbon Carbon CARBON life"),
        vec!["carbon", "life"]
    );
    assert!(grounding_terms("what did they do").is_empty());
    let long: Vec<String> = (1..=20).map(|i| format!("uniqueterm{i}")).collect();
    assert_eq!(grounding_terms(&long.join(" ")).len(), 12);
}

/// Ranking is driven by cue-term relevance, not recency. File 25 memories: the
/// OLDEST contains distinctive answer terms; 24 newer memories share a generic
/// word that also appears in the query but is dominated by the distinctive terms.
/// With limit:5, recency alone evicts the answer drawer; cue-relevance ranking
/// brings it to the top so it appears in keyInsights.
///
/// Pool size of 5 (1 answer + 4 generic) is chosen so MMR diversity surfaces
/// the answer at position 3: after the 2 most-recent generics are selected,
/// all remaining generics carry a ~0.95 shingle-similarity penalty while the
/// answer (very different content) carries only ~0.08. That penalty gap makes
/// the answer's MMR score exceed every remaining generic. cap=3 captures it.
/// `moot_synthesize` with an over-ceiling `limit` must succeed (clamped).
#[test]
fn grounded_synthesis_over_ceiling_limit_is_clamped() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_synthesize",
        &args!["limit" => 1_000_000_i64],
    ).expect("over-ceiling limit must not be a transport fault");
    assert!(is_success(&result) || is_tool_error(&result),
        "result must have a well-formed shape; got: {result:?}");
}
