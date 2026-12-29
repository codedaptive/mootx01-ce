// codechi:test rit
//! A failing transform or ingress hook is contained; a failing ingress hook of a
//! gating concern halts the chain fail-closed.

use serving_lib::JsonValue;
use aria_mcp::v2::call_chain::{
    V2CallChain, V2ChainRegistration, V2EgressDecision, V2EgressHook, V2HaltReason, V2HookPhase,
};
use serde_json::Value as SjValue;

use super::support::{append_marker, jobj, test_err};

// ---------------------------------------------------------------------------
// 8
// ---------------------------------------------------------------------------

#[test]
fn a_failing_transform_is_contained_and_the_chain_continues() {
    let chain = V2CallChain::new(vec![
        V2ChainRegistration::new("failing-transform").with_egress(
            10,
            V2EgressHook::Transform(Box::new(|_, _, _| Err(test_err("transform-intentional")))),
        ),
        V2ChainRegistration::new("surviving-marker")
            .with_egress(20, V2EgressHook::Transform(append_marker("|survived"))),
    ])
    .unwrap();

    let ingress = chain.run_ingress("t", jobj([]));
    let egress = chain.run_egress("t", SjValue::String("base".to_owned()), &ingress);

    assert_eq!(egress.result, SjValue::String("base|survived".to_owned()));
    assert_eq!(egress.halt, V2HaltReason::None);
    assert_eq!(egress.failures.len(), 1);
    assert_eq!(egress.failures[0].concern_name, "failing-transform");
    assert_eq!(egress.failures[0].phase, V2HookPhase::Egress);
}

// ---------------------------------------------------------------------------
// 10
// ---------------------------------------------------------------------------

#[test]
fn a_failing_ingress_hook_discards_its_mutation_and_skips_its_egress_partner() {
    let chain = V2CallChain::new(vec![
        // Concern whose ingress returns Err — mutation discarded, egress skipped.
        V2ChainRegistration::new("failing-ingress")
            .with_ingress(
                10,
                Box::new(|_, _| Err(test_err("ingress-intentional"))),
            )
            .with_egress(
                10,
                V2EgressHook::Transform(append_marker("|failing-egress-ran")),
            ),
        // A second concern whose ingress mutates args and egress appends a marker.
        V2ChainRegistration::new("healthy")
            .with_ingress(
                20,
                Box::new(|_, args| {
                    if let JsonValue::Object(mut d) = args {
                        d.insert("healthy-key".to_owned(), JsonValue::Bool(true));
                        Ok((JsonValue::Object(d), Some(JsonValue::String("healthy-state".to_owned()))))
                    } else {
                        Ok((args, None))
                    }
                }),
            )
            .with_egress(20, V2EgressHook::Transform(append_marker("|healthy-ran"))),
    ])
    .unwrap();

    let args = jobj([("original", JsonValue::String("yes".to_owned()))]);
    let ingress = chain.run_ingress("t", args);

    // Failing ingress: no mutation visible (original key still present).
    if let JsonValue::Object(ref d) = ingress.arguments {
        assert_eq!(d.get("original"), Some(&JsonValue::String("yes".to_owned())));
    }
    // No state recorded for the failing concern.
    assert!(ingress.state.get("failing-ingress").is_none());
    // Healthy ingress: mutation present.
    if let JsonValue::Object(ref d) = ingress.arguments {
        assert_eq!(d.get("healthy-key"), Some(&JsonValue::Bool(true)));
    }
    assert_eq!(
        ingress.state.get("healthy"),
        Some(&JsonValue::String("healthy-state".to_owned()))
    );
    assert_eq!(ingress.failures.len(), 1);
    assert_eq!(ingress.failures[0].concern_name, "failing-ingress");
    assert_eq!(ingress.failures[0].phase, V2HookPhase::Ingress);

    let egress = chain.run_egress("t", SjValue::String("base".to_owned()), &ingress);

    // Failing concern's egress must not have run — its marker is absent.
    if let SjValue::String(ref s) = egress.result {
        assert!(!s.contains("|failing-egress-ran"), "failing egress must not have run");
    }
    assert_eq!(egress.result, SjValue::String("base|healthy-ran".to_owned()));
    assert_eq!(egress.halt, V2HaltReason::None);
    assert!(egress.failures.is_empty());
}

// ---------------------------------------------------------------------------
// 11
// ---------------------------------------------------------------------------

#[test]
fn a_failing_ingress_hook_of_a_gating_concern_halts_fail_closed() {
    let chain = V2CallChain::new(vec![
        // Gating concern whose ingress returns Err.
        V2ChainRegistration::new("lost-gate")
            .with_ingress(
                10,
                Box::new(|_, _| Err(test_err("gate-ingress-intentional"))),
            )
            .with_egress(
                10,
                V2EgressHook::Gate(Box::new(|_, result, _| Ok(V2EgressDecision::Pass(result)))),
            ),
        // Later transform — must NOT run because the gate's ingress failed.
        V2ChainRegistration::new("after-gate")
            .with_egress(20, V2EgressHook::Transform(append_marker("|after-gate-ran"))),
    ])
    .unwrap();

    let ingress = chain.run_ingress("t", jobj([]));
    let egress = chain.run_egress("t", SjValue::String("base".to_owned()), &ingress);

    // Rule 4: failed ingress on a gating concern halts fail-closed. Payload is unmodified.
    assert_eq!(egress.result, SjValue::String("base".to_owned()));
    assert_eq!(egress.halt, V2HaltReason::GateFailed("lost-gate".to_owned()));
    if let SjValue::String(ref s) = egress.result {
        assert!(!s.contains("|after-gate-ran"), "after-gate marker must not appear");
    }
}
