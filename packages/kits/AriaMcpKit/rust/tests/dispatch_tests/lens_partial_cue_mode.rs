// codechi:test rit
//! moot_lens_partial_cue mode argument: ranking per mode and the unknown-mode refusal.

use crate::dispatch_support::is_success;
use super::support_cue::{new_cue_registry, make_cue_dispatcher, cue_tools_call, cue_dispatch_unwrap, seed_cue_memory};

use serving_lib::JSONRPCErrorCode;

// ---------------------------------------------------------------------------
// 12. Lens tools — success + error paths (moot_lens_* prefix)
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// moot_lens_partial_cue mode argument — discrimination tests
//
// These tests route through the production v2 surface path
// (surface/selected_surface_decode.rs → v2/recall_lens/v2_recall_lens_request_decode.rs V2RecallLensRequest::decode →
// lens_lower/partial_cue.rs CoordinatorRecallLensLower::partial_cue),
// which uses "anchor_memory_id" and wires the CueMode argument.
// ---------------------------------------------------------------------------

#[test]
fn lens_partial_cue_mode_feels_like_ranks_struct_match_first() {
    // feelsLike uses structure block (block0) as
    // the match dimension and concept block (block1) as the differ dimension.
    //
    // anchor: Normal sensitivity, UDC "004"
    // memA:   Normal sensitivity (same structure), UDC "530" (different concept)
    //         → feelsLike score = match_struct(1.0) * differ_concept(>0) → positive
    // memB:   Elevated sensitivity (different structure), UDC "004" (same concept)
    //         → feelsLike score = match_struct(<1) * differ_concept(0) = 0
    //
    // Expected: memA ranked first because its score > 0 while memB's score == 0.
    //
    // Routes through the selected v2 surface (`Dispatcher::handle`).
    use locus_kit::provenance::Sensitivity;

    // TRANSIENT (no charter drawers) so only the seeded memories compete.
    let registry = new_cue_registry();
    // Seed memories before consuming the registry in the dispatcher.
    let anchor_id = seed_cue_memory(&registry, "cue-mode anchor memory", "004", Sensitivity::Normal);
    let mem_a_id  = seed_cue_memory(&registry, "cue-mode feels-like target", "530", Sensitivity::Normal);
    let _mem_b_id = seed_cue_memory(&registry, "cue-mode about-this target", "004", Sensitivity::Elevated);
    let dispatcher = make_cue_dispatcher(registry);

    let result = cue_dispatch_unwrap(
        &dispatcher,
        cue_tools_call("moot_lens_partial_cue", serde_json::json!({
            "anchor_memory_id": anchor_id,
            "mode": "feelsLike",
            "limit": 5
        })),
    );

    assert!(is_success(&result), "feelsLike must succeed; got: {result:?}");
    let top_id = result["structuredContent"]["data"]["results"][0]["id"]
        .as_str()
        .expect("results[0].id must be present");
    assert_eq!(
        top_id, mem_a_id,
        "feelsLike must rank same-structure / different-concept memory first"
    );
}

#[test]
fn lens_partial_cue_mode_about_this_ranks_concept_match_first() {
    // aboutThis uses concept block (block1) as the
    // match dimension and structure block (block0) as the differ dimension.
    //
    // anchor: Normal sensitivity, UDC "004"
    // memA:   Normal sensitivity (same structure), UDC "530" (different concept)
    //         → aboutThis score = match_concept(<1) * differ_struct(0) = 0
    // memB:   Elevated sensitivity (different structure), UDC "004" (same concept)
    //         → aboutThis score = match_concept(1.0) * differ_struct(>0) → positive
    //
    // Expected: memB ranked first because its score > 0 while memA's score == 0.
    //
    // Routes through the v2 surface (Dispatcher::handle) — see
    // lens_partial_cue_mode_feels_like_ranks_struct_match_first for rationale.
    use locus_kit::provenance::Sensitivity;

    // TRANSIENT (no charter drawers) so only the seeded memories compete.
    let registry = new_cue_registry();
    let anchor_id = seed_cue_memory(&registry, "cue-mode anchor memory", "004", Sensitivity::Normal);
    let _mem_a_id = seed_cue_memory(&registry, "cue-mode feels-like target", "530", Sensitivity::Normal);
    let mem_b_id  = seed_cue_memory(&registry, "cue-mode about-this target", "004", Sensitivity::Elevated);
    let dispatcher = make_cue_dispatcher(registry);

    let result = cue_dispatch_unwrap(
        &dispatcher,
        cue_tools_call("moot_lens_partial_cue", serde_json::json!({
            "anchor_memory_id": anchor_id,
            "mode": "aboutThis",
            "limit": 5
        })),
    );

    assert!(is_success(&result), "aboutThis must succeed; got: {result:?}");
    let top_id = result["structuredContent"]["data"]["results"][0]["id"]
        .as_str()
        .expect("results[0].id must be present");
    assert_eq!(
        top_id, mem_b_id,
        "aboutThis must rank same-concept / different-structure memory first"
    );
}

#[test]
fn lens_partial_cue_mode_from_then_score_differs_from_feels_like() {
    // fromThen uses temporal block (block2, which
    // includes a random lineageHash) as the match dimension. Because lineageHashes
    // are drawn independently, match_temporal ≠ match_struct with overwhelming
    // probability, so the top result score changes between modes.
    //
    // Assertion: the score returned for the same top result differs between
    // feelsLike and fromThen runs. Probability of false failure ≈ 2^-64.
    //
    // Routes through the v2 surface (Dispatcher::handle) — see
    // lens_partial_cue_mode_feels_like_ranks_struct_match_first for rationale.
    use locus_kit::provenance::Sensitivity;

    // TRANSIENT (no charter drawers) so only the seeded memories compete.
    let registry = new_cue_registry();
    let anchor_id = seed_cue_memory(&registry, "cue-mode anchor fromThen", "004", Sensitivity::Normal);
    seed_cue_memory(&registry, "cue-mode fromThen peer", "530", Sensitivity::Normal);
    let dispatcher = make_cue_dispatcher(registry);

    let fl_result = cue_dispatch_unwrap(
        &dispatcher,
        cue_tools_call("moot_lens_partial_cue", serde_json::json!({
            "anchor_memory_id": anchor_id,
            "mode": "feelsLike",
            "limit": 5
        })),
    );

    let ft_result = cue_dispatch_unwrap(
        &dispatcher,
        cue_tools_call("moot_lens_partial_cue", serde_json::json!({
            "anchor_memory_id": anchor_id,
            "mode": "fromThen",
            "limit": 5
        })),
    );

    assert!(is_success(&fl_result), "feelsLike must succeed; got: {fl_result:?}");
    assert!(is_success(&ft_result), "fromThen must succeed; got: {ft_result:?}");

    let fl_score = fl_result["structuredContent"]["data"]["results"][0]["score"]
        .as_f64()
        .expect("feelsLike results[0].score must be present");
    let ft_score = ft_result["structuredContent"]["data"]["results"][0]["score"]
        .as_f64()
        .expect("fromThen results[0].score must be present");

    assert_ne!(
        fl_score, ft_score,
        "fromThen top score ({ft_score}) must differ from feelsLike top score ({fl_score})"
    );
}

#[test]
fn lens_partial_cue_unknown_mode_returns_invalid_params() {
    // An unknown mode value must be rejected at
    // decode time as INVALID_PARAMS — not silently coerced to a default and not
    // returned as an isError:true operational refusal.
    //
    // In the v2 surface path, V2RecallLensRequest::decode validates mode at
    // schema decode time (recall_lens/v2_recall_lens_request_decode.rs) and propagates a V2InvalidArgument
    // → INVALID_PARAMS. The Dispatcher::handle response therefore carries
    // `error.code == INVALID_PARAMS` rather than a `result` with isError:true.
    //
    // A valid anchor is not required — the mode guard fires at decode, before
    // the anchor is resolved.
    //
    // Routes through the v2 surface (Dispatcher::handle) — see
    // lens_partial_cue_mode_feels_like_ranks_struct_match_first for rationale.
    // TRANSIENT (no charter drawers) — the mode guard fires at decode time
    // so the estate contents do not affect the outcome.
    let registry = new_cue_registry();
    let dispatcher = make_cue_dispatcher(registry);

    let response = serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&cue_tools_call(
            "moot_lens_partial_cue",
            serde_json::json!({
                "anchor_memory_id": "00000000-0000-0000-0000-000000000001",
                "mode": "banana"
            }),
        )).encoded())
    .expect("response must serialize");

    // Protocol-level error (not isError:true) because decode fails before the
    // tool runner is invoked.
    assert!(
        response.get("error").is_some(),
        "unknown mode must produce a protocol error response; got: {response:?}"
    );
    assert_eq!(
        response["error"]["code"],
        serde_json::json!(JSONRPCErrorCode::INVALID_PARAMS),
        "unknown mode must produce INVALID_PARAMS; got response: {response:?}"
    );
    // Parity gate: both ports must expose a machine-readable allowed list so
    // clients can enumerate valid modes without parsing the message string.
    // Both ports sort alphabetically, so order is part of the contract.
    let allowed = &response["error"]["data"]["allowed"];
    assert!(
        allowed.is_array(),
        "error data.allowed must be an array; got: {response:?}"
    );
    let allowed_values: Vec<String> = allowed
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    assert_eq!(
        allowed_values,
        vec!["aboutThis", "feelsLike", "fromThen"],
        "error data.allowed must be sorted alphabetically and contain exactly the three valid mode values; got: {allowed:?}"
    );
    // Parity gate: both ports must expose a machine-readable correction hint.
    // The hint tells clients which values are valid without parsing the message.
    let correction = &response["error"]["data"]["correction"];
    assert!(
        correction.is_string() && !correction.as_str().unwrap_or("").is_empty(),
        "error data.correction must be a non-empty string; got: {response:?}"
    );
}
