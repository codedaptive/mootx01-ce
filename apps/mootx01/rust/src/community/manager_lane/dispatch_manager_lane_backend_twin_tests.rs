// codechi:test zit
use super::DispatchManagerLaneBackend;
use super::super::manager_lane_backend::ManagerLaneBackend;
use super::super::manager_lane_scope::ManagerLaneScope;
use super::tests::{Call, FakeDispatch};
use crate::community::manager_lane::manager_lane_test_support::answer;
use serde_json::json;

#[test]
fn notification_with_params_has_no_reply() {
    let dispatch = FakeDispatch::default();
    let backend = DispatchManagerLaneBackend::new(dispatch.clone());
    assert_eq!(
        backend.handle(json!({"jsonrpc":"2.0", "method":ManagerLaneScope::HOSTED_ESTATES_METHOD, "params":{}})),
        None
    );
    assert_eq!(*dispatch.calls.lock().unwrap(), vec![]);
}

#[test]
fn null_id_with_params_is_handed_to_invalid_params() {
    let dispatch = FakeDispatch::default();
    let backend = DispatchManagerLaneBackend::new(dispatch.clone());
    assert_eq!(
        backend.handle(json!({"jsonrpc":"2.0", "id":null, "method":ManagerLaneScope::HOSTED_ESTATES_METHOD, "params":{}})),
        Some(answer("invalid"))
    );
    assert_eq!(
        *dispatch.calls.lock().unwrap(),
        vec![Call::InvalidParams(json!(null), "Invalid hosted estates request".into())]
    );
}
