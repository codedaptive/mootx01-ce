// codechi:test zit
use serde_json::json;
use super::{execute_memory_search_under, V2CeilingSource, V2CoreMemoryOperation, V2MemorySearchRequest, V2Sensitivity};
use super::test_support::Harness;

#[test]
fn search_authorization_receives_the_explicit_ceiling() {
    let harness = Harness::new();
    harness.ledger.grant_secret(1_000);
    let request = V2MemorySearchRequest::decode(&json!({"query":"lake"}).try_into().unwrap()).unwrap();
    execute_memory_search_under(request, &harness.dependencies(), V2CeilingSource::Fixed(Some(V2Sensitivity::Elevated))).unwrap();
    assert_eq!(*harness.seen.lock().unwrap(), vec![(V2CoreMemoryOperation::Search, Some(V2Sensitivity::Elevated))]);
}
