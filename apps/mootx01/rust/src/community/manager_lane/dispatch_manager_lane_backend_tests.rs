// codechi:test rit
use super::DispatchManagerLaneBackend;
use super::super::manager_lane_backend::ManagerLaneBackend;
use super::super::manager_lane_dispatch::ManagerLaneDispatch;
use super::super::manager_lane_scope::ManagerLaneScope;
use crate::community::manager_lane::manager_lane_test_support::answer;
use serde_json::{json, Value};
use serving_lib::JSONRPCResponse;
use std::sync::{Arc, Mutex};

#[derive(Debug, PartialEq)]
pub(super) enum Call {
    IsCommunityTool(String),
    Authenticated(Value),
    HostedEstates(Value),
    InvalidParams(Value, String),
    Lattice,
    AdminEstates,
}

#[derive(Clone, Default)]
pub(super) struct FakeDispatch {
    pub(super) calls: Arc<Mutex<Vec<Call>>>,
    authenticated_returns_none: bool,
}

impl ManagerLaneDispatch for FakeDispatch {
    fn is_community_tool(&self, name: &str) -> bool {
        self.calls.lock().unwrap().push(Call::IsCommunityTool(name.into()));
        name == "community.example"
    }

    fn authenticated(&self, request: &Value) -> Option<JSONRPCResponse> {
        self.calls.lock().unwrap().push(Call::Authenticated(request.clone()));
        if self.authenticated_returns_none { None } else { Some(answer("authenticated")) }
    }

    fn hosted_estates(&self, id: &Value) -> JSONRPCResponse {
        self.calls.lock().unwrap().push(Call::HostedEstates(id.clone()));
        answer("hosted")
    }

    fn invalid_params(&self, id: &Value, message: &str) -> JSONRPCResponse {
        self.calls.lock().unwrap().push(Call::InvalidParams(id.clone(), message.into()));
        answer("invalid")
    }

    fn lattice(&self) -> (u16, Vec<u8>) {
        self.calls.lock().unwrap().push(Call::Lattice);
        (207, b"lattice-body".to_vec())
    }

    fn admin_estates(&self) -> (u16, Vec<u8>) {
        self.calls.lock().unwrap().push(Call::AdminEstates);
        (418, b"admin-body".to_vec())
    }
}

#[test]
fn notification_without_params_has_no_reply() {
    let dispatch = FakeDispatch::default();
    let backend = DispatchManagerLaneBackend::new(dispatch.clone());
    for request in [
        json!({"jsonrpc":"2.0", "method":"ping"}),
        json!({"jsonrpc":"2.0", "method":"tools/call", "params":{"name":"community.example"}}),
        json!({"jsonrpc":"2.0", "method":ManagerLaneScope::HOSTED_ESTATES_METHOD}),
        json!({"jsonrpc":"2.0", "method":ManagerLaneScope::HOSTED_ESTATES_METHOD, "params":null}),
        json!({"jsonrpc":"2.0", "method":"other"}),
    ] {
        assert_eq!(backend.handle(request), None);
        assert_eq!(*dispatch.calls.lock().unwrap(), vec![]);
    }
}

#[test]
fn null_id_is_present_and_answered() {
    let dispatch = FakeDispatch::default();
    let backend = DispatchManagerLaneBackend::new(dispatch.clone());
    let request = json!({"jsonrpc":"2.0", "id":null, "method":"ping"});
    assert_eq!(backend.handle(request.clone()), Some(answer("authenticated")));
    assert_eq!(*dispatch.calls.lock().unwrap(), vec![Call::Authenticated(request)]);
}

#[test]
fn hosted_estates_without_params_dispatches_with_id() {
    for id in [json!(null), json!(42), json!("estate-request")] {
        let dispatch = FakeDispatch::default();
        let backend = DispatchManagerLaneBackend::new(dispatch.clone());
        assert_eq!(backend.handle(json!({"jsonrpc":"2.0", "id":id, "method":ManagerLaneScope::HOSTED_ESTATES_METHOD})), Some(answer("hosted")));
        assert_eq!(*dispatch.calls.lock().unwrap(), vec![Call::HostedEstates(id)]);
    }
}

#[test]
fn hosted_estates_with_any_params_is_invalid() {
    for params in [json!(null), json!({}), json!([]), json!({"unexpected":true})] {
        let dispatch = FakeDispatch::default();
        let backend = DispatchManagerLaneBackend::new(dispatch.clone());
        assert_eq!(backend.handle(json!({"jsonrpc":"2.0", "id":"req-7", "method":ManagerLaneScope::HOSTED_ESTATES_METHOD, "params":params})), Some(answer("invalid")));
        assert_eq!(*dispatch.calls.lock().unwrap(), vec![Call::InvalidParams(json!("req-7"), "Invalid hosted estates request".into())]);
    }
}

#[test]
fn other_methods_forward_the_unchanged_request_and_response() {
    for request in [
        json!({"jsonrpc":"2.0", "id":5, "method":"ping", "extra":{"nested":[1,2]}}),
        json!({"jsonrpc":"2.0", "id":"call-1", "method":"tools/call", "params":{"name":"community.example", "arguments":{"x":3}}}),
        json!({"jsonrpc":"2.0", "id":false, "method":"other", "params":null}),
    ] {
        let dispatch = FakeDispatch::default();
        let backend = DispatchManagerLaneBackend::new(dispatch.clone());
        assert_eq!(backend.handle(request.clone()), Some(answer("authenticated")));
        assert_eq!(*dispatch.calls.lock().unwrap(), vec![Call::Authenticated(request)]);
    }
}

#[test]
fn authenticated_none_is_forwarded() {
    let dispatch = FakeDispatch { authenticated_returns_none: true, ..Default::default() };
    let backend = DispatchManagerLaneBackend::new(dispatch.clone());
    let request = json!({"jsonrpc":"2.0", "id":9, "method":"ping"});
    assert_eq!(backend.handle(request.clone()), None);
    assert_eq!(*dispatch.calls.lock().unwrap(), vec![Call::Authenticated(request)]);
}

#[test]
fn community_tool_classification_is_delegated() {
    let dispatch = FakeDispatch::default();
    let backend = DispatchManagerLaneBackend::new(dispatch.clone());
    assert!(backend.is_community_tool("community.example"));
    assert!(!backend.is_community_tool("provider.example"));
    assert_eq!(*dispatch.calls.lock().unwrap(), vec![Call::IsCommunityTool("community.example".into()), Call::IsCommunityTool("provider.example".into())]);
}

#[test]
fn lattice_response_is_delegated() {
    let dispatch = FakeDispatch::default();
    let backend = DispatchManagerLaneBackend::new(dispatch.clone());
    assert_eq!(backend.lattice_response(), (207, b"lattice-body".to_vec()));
    assert_eq!(*dispatch.calls.lock().unwrap(), vec![Call::Lattice]);
}

#[test]
fn admin_estates_response_is_delegated() {
    let dispatch = FakeDispatch::default();
    let backend = DispatchManagerLaneBackend::new(dispatch.clone());
    assert_eq!(backend.admin_estates_response(), (418, b"admin-body".to_vec()));
    assert_eq!(*dispatch.calls.lock().unwrap(), vec![Call::AdminEstates]);
}
