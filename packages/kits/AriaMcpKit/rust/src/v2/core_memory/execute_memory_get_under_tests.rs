// codechi:test zit
use serde_json::json;
use super::{execute_memory_get_under, V2CeilingSource, V2CoreMemoryOperation, V2MemoryGetRequest, V2Sensitivity};
use super::test_support::Harness;

#[test]
fn get_authorization_receives_the_explicit_ceiling() {
    let harness = Harness::new();
    harness.ledger.grant_secret(1_000);
    let request = V2MemoryGetRequest::decode(&json!({"memory_id":"11111111-2222-3333-4444-555555555555"}).try_into().unwrap()).unwrap();
    execute_memory_get_under(request, &harness.dependencies(), V2CeilingSource::Fixed(Some(V2Sensitivity::Elevated))).unwrap();
    assert_eq!(*harness.seen.lock().unwrap(), vec![(V2CoreMemoryOperation::Get, Some(V2Sensitivity::Elevated))]);
}
