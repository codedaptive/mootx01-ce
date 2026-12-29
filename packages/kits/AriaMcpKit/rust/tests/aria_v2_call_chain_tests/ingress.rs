// codechi:test rit
//! Ingress hooks rewrite the arguments before decode, and each concern's
//! ingress state reaches only its own egress hook.

use std::collections::BTreeMap;

use serving_lib::JsonValue;
use aria_mcp::v2::call_chain::{V2CallChain, V2ChainRegistration, V2EgressHook, V2HaltReason};
use aria_mcp::v2::codec::strict_object;
use serde_json::Value as SjValue;

use super::support::jobj;

// ---------------------------------------------------------------------------
// 2
// ---------------------------------------------------------------------------

#[test]
fn ingress_strips_key_and_the_decoder_never_sees_it() {
    let mut raw = BTreeMap::new();
    raw.insert("query".to_owned(), JsonValue::String("x".to_owned()));
    raw.insert("echo_query".to_owned(), JsonValue::Bool(true));
    let raw_args = JsonValue::Object(raw);

    // Half 1: decode without the chain — must fail, error must name echo_query.
    let result_without_chain = strict_object(&raw_args, ["query"]);
    assert!(
        result_without_chain.is_err(),
        "strict_object should reject echo_query"
    );
    let err = result_without_chain.unwrap_err();
    assert_eq!(err.path, "$.echo_query");

    // Half 2: run ingress that strips echo_query, then decode — must succeed.
    let chain = V2CallChain::new(vec![V2ChainRegistration::new("echo-query-stripper")
        .with_ingress(
            10,
            Box::new(|_, args| {
                if let JsonValue::Object(mut dict) = args {
                    dict.remove("echo_query");
                    Ok((JsonValue::Object(dict), None))
                } else {
                    Ok((args, None))
                }
            }),
        )])
    .unwrap();

    let outcome = chain.run_ingress("moot_memory_search", raw_args);
    // The stripped arguments must decode cleanly with only "query" allowed.
    let decoded = strict_object(&outcome.arguments, ["query"]);
    assert!(decoded.is_ok(), "strict_object should succeed after stripping echo_query");
    let decoded_map = decoded.unwrap();
    assert_eq!(decoded_map.get("query"), Some(&JsonValue::String("x".to_owned())));
}

// ---------------------------------------------------------------------------
// 3
// ---------------------------------------------------------------------------

#[test]
fn ingress_state_reaches_its_own_egress_hook_exactly() {
    let sentinel: JsonValue = JsonValue::String("distinctive-sentinel-abc123".to_owned());
    let sentinel_clone = sentinel.clone();

    let chain = V2CallChain::new(vec![V2ChainRegistration::new("state-carrier")
        .with_ingress(
            10,
            Box::new(move |_, args| Ok((args, Some(sentinel_clone.clone())))),
        )
        .with_egress(
            10,
            V2EgressHook::Transform(Box::new(move |_, _result, state| {
                if state == Some(&sentinel) {
                    Ok(SjValue::String("state-matched".to_owned()))
                } else {
                    Ok(SjValue::String("state-mismatch".to_owned()))
                }
            })),
        )])
    .unwrap();

    let ingress = chain.run_ingress("moot_memory_search", jobj([("q", JsonValue::String("y".to_owned()))]));
    let egress = chain.run_egress("moot_memory_search", SjValue::String("base".to_owned()), &ingress);

    assert_eq!(egress.result, SjValue::String("state-matched".to_owned()));
    assert_eq!(egress.halt, V2HaltReason::None);
    assert!(egress.failures.is_empty());
}

// ---------------------------------------------------------------------------
// 4
// ---------------------------------------------------------------------------

#[test]
fn state_is_delivered_only_to_its_own_concern() {
    let alpha_state = JsonValue::String("alpha-tag".to_owned());
    let beta_state = JsonValue::String("beta-tag".to_owned());

    let alpha_s = alpha_state.clone();
    let beta_s = beta_state.clone();
    let alpha_s2 = alpha_state.clone();
    let beta_s2 = beta_state.clone();
    let alpha_s3 = alpha_state.clone();
    let beta_s3 = beta_state.clone();

    let chain = V2CallChain::new(vec![
        V2ChainRegistration::new("alpha")
            .with_ingress(10, Box::new(move |_, args| Ok((args, Some(alpha_s.clone())))))
            .with_egress(
                10,
                V2EgressHook::Transform(Box::new(move |_, result, state| {
                    if let SjValue::String(s) = result {
                        // Explicitly verify beta's tag is absent.
                        if state == Some(&beta_s) {
                            return Ok(SjValue::String(format!("{s}|alpha-received-beta-state")));
                        }
                        if state == Some(&alpha_s2) {
                            return Ok(SjValue::String(format!("{s}|alpha-ok")));
                        }
                        Ok(SjValue::String(format!("{s}|alpha-wrong-state")))
                    } else {
                        Ok(result)
                    }
                })),
            ),
        V2ChainRegistration::new("beta")
            .with_ingress(20, Box::new(move |_, args| Ok((args, Some(beta_s2.clone())))))
            .with_egress(
                20,
                V2EgressHook::Transform(Box::new(move |_, result, state| {
                    if let SjValue::String(s) = result {
                        // Explicitly verify alpha's tag is absent.
                        if state == Some(&alpha_s3) {
                            return Ok(SjValue::String(format!("{s}|beta-received-alpha-state")));
                        }
                        if state == Some(&beta_s3) {
                            return Ok(SjValue::String(format!("{s}|beta-ok")));
                        }
                        Ok(SjValue::String(format!("{s}|beta-wrong-state")))
                    } else {
                        Ok(result)
                    }
                })),
            ),
    ])
    .unwrap();

    let ingress = chain.run_ingress("moot_memory_search", jobj([("q", JsonValue::String("y".to_owned()))]));
    let egress = chain.run_egress("moot_memory_search", SjValue::String("base".to_owned()), &ingress);

    assert_eq!(egress.result, SjValue::String("base|alpha-ok|beta-ok".to_owned()));
    assert_eq!(egress.halt, V2HaltReason::None);
    assert!(egress.failures.is_empty());
}
