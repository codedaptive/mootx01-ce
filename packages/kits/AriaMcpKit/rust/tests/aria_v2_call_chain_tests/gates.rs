// codechi:test zit
//! Egress gates: a firing gate halts the chain, a passing gate lets it
//! complete, and a failing gate halts it fail-closed.

use aria_mcp::v2::call_chain::{
    V2CallChain, V2ChainRegistration, V2EgressDecision, V2EgressHook, V2HaltReason, V2HookPhase,
};
use serde_json::Value as SjValue;

use super::support::{append_marker, jobj, test_err};

// ---------------------------------------------------------------------------
// 6
// ---------------------------------------------------------------------------

#[test]
fn a_firing_gate_skips_every_later_egress_hook() {
    let chain = V2CallChain::new(vec![
        V2ChainRegistration::new("guard").with_egress(
            10,
            V2EgressHook::Gate(Box::new(|_, _, _| {
                Ok(V2EgressDecision::Halt(SjValue::String("halted-by-guard".to_owned())))
            })),
        ),
        V2ChainRegistration::new("late-marker")
            .with_egress(20, V2EgressHook::Transform(append_marker("|late"))),
    ])
    .unwrap();

    let ingress = chain.run_ingress("t", jobj([]));
    let egress = chain.run_egress("t", SjValue::String("base".to_owned()), &ingress);

    assert_eq!(egress.result, SjValue::String("halted-by-guard".to_owned()));
    assert_eq!(egress.halt, V2HaltReason::GateFired("guard".to_owned()));
    // Late marker must be absent from the result.
    if let SjValue::String(ref s) = egress.result {
        assert!(!s.contains("|late"), "late marker must not appear after gate fires");
    }
    assert!(egress.failures.is_empty());
}

// ---------------------------------------------------------------------------
// 7
// ---------------------------------------------------------------------------

#[test]
fn a_passing_gate_lets_the_chain_complete() {
    let chain = V2CallChain::new(vec![
        V2ChainRegistration::new("permissive-guard").with_egress(
            10,
            V2EgressHook::Gate(Box::new(|_, result, _| Ok(V2EgressDecision::Pass(result)))),
        ),
        V2ChainRegistration::new("late-marker")
            .with_egress(20, V2EgressHook::Transform(append_marker("|late"))),
    ])
    .unwrap();

    let ingress = chain.run_ingress("t", jobj([]));
    let egress = chain.run_egress("t", SjValue::String("base".to_owned()), &ingress);

    assert_eq!(egress.result, SjValue::String("base|late".to_owned()));
    assert_eq!(egress.halt, V2HaltReason::None);
    assert!(egress.failures.is_empty());
}

// ---------------------------------------------------------------------------
// 9
// ---------------------------------------------------------------------------

#[test]
fn a_failing_gate_halts_the_chain_fail_closed() {
    let chain = V2CallChain::new(vec![
        V2ChainRegistration::new("erroring-gate").with_egress(
            10,
            V2EgressHook::Gate(Box::new(|_, _, _| Err(test_err("gate-intentional")))),
        ),
        V2ChainRegistration::new("late-marker")
            .with_egress(20, V2EgressHook::Transform(append_marker("|late"))),
    ])
    .unwrap();

    let ingress = chain.run_ingress("t", jobj([]));
    let egress = chain.run_egress("t", SjValue::String("base".to_owned()), &ingress);

    // Gate error halts fail-closed — payload is unmodified and late marker is absent.
    assert_eq!(egress.result, SjValue::String("base".to_owned()));
    assert_eq!(egress.halt, V2HaltReason::GateFailed("erroring-gate".to_owned()));
    // Late marker must be absent — chain halted.
    if let SjValue::String(ref s) = egress.result {
        assert!(!s.contains("|late"), "late marker must not appear after gate error");
    }
    assert_eq!(egress.failures.len(), 1);
    assert_eq!(egress.failures[0].concern_name, "erroring-gate");
    assert_eq!(egress.failures[0].phase, V2HookPhase::Egress);
}
