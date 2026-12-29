// codechi:test zit
//! Egress hooks run in declared position order, not registration order.

use aria_mcp::v2::call_chain::{V2CallChain, V2ChainRegistration, V2EgressHook};
use serde_json::Value as SjValue;

use super::support::{append_marker, jobj};

// ---------------------------------------------------------------------------
// 5
// ---------------------------------------------------------------------------

#[test]
fn egress_hooks_run_in_declared_order_not_textual_order() {
    // Part A: register "hi" (position 20) before "lo" (position 10) in
    // textual order.  Declared order must win: "lo" marker appears before "hi".
    let chain_a = V2CallChain::new(vec![
        // Textually first, declared position 20 — should run SECOND.
        V2ChainRegistration::new("hi").with_egress(20, V2EgressHook::Transform(append_marker("|hi"))),
        // Textually second, declared position 10 — should run FIRST.
        V2ChainRegistration::new("lo").with_egress(10, V2EgressHook::Transform(append_marker("|lo"))),
    ])
    .unwrap();

    let ingress_a = chain_a.run_ingress("t", jobj([]));
    let egress_a = chain_a.run_egress("t", SjValue::String("base".to_owned()), &ingress_a);
    assert_eq!(egress_a.result, SjValue::String("base|lo|hi".to_owned()));

    // Part B: same names, positions unchanged — textual order is "lo"
    // before "hi", same declared positions, same result expected.
    let chain_b = V2CallChain::new(vec![
        V2ChainRegistration::new("lo").with_egress(10, V2EgressHook::Transform(append_marker("|lo"))),
        V2ChainRegistration::new("hi").with_egress(20, V2EgressHook::Transform(append_marker("|hi"))),
    ])
    .unwrap();

    let ingress_b = chain_b.run_ingress("t", jobj([]));
    let egress_b = chain_b.run_egress("t", SjValue::String("base".to_owned()), &ingress_b);
    assert_eq!(egress_b.result, SjValue::String("base|lo|hi".to_owned()));

    // Part C: swap positions so "lo" gets 20 and "hi" gets 10.  Order must flip.
    let chain_c = V2CallChain::new(vec![
        V2ChainRegistration::new("lo").with_egress(20, V2EgressHook::Transform(append_marker("|lo"))),
        V2ChainRegistration::new("hi").with_egress(10, V2EgressHook::Transform(append_marker("|hi"))),
    ])
    .unwrap();

    let ingress_c = chain_c.run_ingress("t", jobj([]));
    let egress_c = chain_c.run_egress("t", SjValue::String("base".to_owned()), &ingress_c);
    assert_eq!(egress_c.result, SjValue::String("base|hi|lo".to_owned()));
}
