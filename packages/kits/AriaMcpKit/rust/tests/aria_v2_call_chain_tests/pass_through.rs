// codechi:test rit
//! An empty chain returns the arguments and the result unchanged.

use serving_lib::JsonValue;
use aria_mcp::v2::call_chain::{V2CallChain, V2HaltReason};
use serde_json::Value as SjValue;

use super::support::jobj;

// ---------------------------------------------------------------------------
// 1
// ---------------------------------------------------------------------------

#[test]
fn empty_chain_returns_arguments_and_result_unchanged() {
    let chain = V2CallChain::new(vec![]).unwrap();
    let args = jobj([("query", JsonValue::String("x".to_owned()))]);
    let result = SjValue::String("original".to_owned());

    let ingress = chain.run_ingress("moot_memory_search", args.clone());
    let egress = chain.run_egress("moot_memory_search", result.clone(), &ingress);

    assert_eq!(ingress.arguments, args);
    assert_eq!(egress.result, result);
    assert_eq!(egress.halt, V2HaltReason::None);
    assert!(egress.failures.is_empty());
    assert!(ingress.failures.is_empty());
}
