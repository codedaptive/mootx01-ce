// codechi:test rit
use std::sync::{Arc, Mutex};
use genius_locus_kit::{EstateCoordinator, handle::EstateHandle};
use serde_json::{json, Value};
use crate::{community_handler::{AuthenticatedLane, CommunityToolHandler, FirstPartyRecallPolicy}, dispatcher::Dispatcher, server::ServerConfig};
use serving_lib::{JSONRPCError, JSONRPCRequest, ResponsePayload};
use super::dispatcher_hand_off::hand_off;

#[derive(Default)]
struct Handler {
    calls: Mutex<Vec<(Arc<Mutex<EstateCoordinator>>, EstateHandle)>>,
    events: Arc<Mutex<Vec<&'static str>>>,
}
impl CommunityToolHandler for Handler {
    fn attach_estate(&self, coordinator: Arc<Mutex<EstateCoordinator>>, handle: EstateHandle) {
        self.calls.lock().unwrap().push((coordinator, handle));
        self.events.lock().unwrap().push("attach");
    }
    fn is_community_tool(&self, name: &str) -> bool { name == "moot_community_probe" }
    fn community_tool_list(&self) -> Vec<Value> { vec![json!({"name":"moot_community_probe","description":"Probe","inputSchema":{"type":"object"}})] }
    fn dispatch(&self, _: &str, _: &Value, _: FirstPartyRecallPolicy) -> Result<Value, JSONRPCError> { Ok(json!({"content":[]})) }
}
fn config(handler: &Arc<Handler>) -> ServerConfig {
    let mut config = ServerConfig::default_inmemory();
    config.community_handler = Some(handler.clone());
    config
}

#[test]
fn attaches_default_estate_exactly_once() {
    let handler = Arc::new(Handler::default());
    let mut config = config(&handler);
    config.registry.register_inmemory("another");
    let expected_handle = config.registry.default.handle.clone();
    let expected_coordinator = Arc::clone(&config.registry.coord);
    let (_dispatcher, _closer) = hand_off(config, None, |_, _| {});
    let calls = handler.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].1.estate_uuid, expected_handle.estate_uuid);
    assert!(Arc::ptr_eq(&calls[0].0, &expected_coordinator));
}

#[test]
fn attachment_precedes_hook() {
    let handler = Arc::new(Handler::default());
    let events = handler.events.clone();
    let (_dispatcher, _closer) = hand_off(config(&handler), None, move |_, _| events.lock().unwrap().push("hook"));
    assert_eq!(*handler.events.lock().unwrap(), vec!["attach", "hook"]);
}

#[test]
fn hook_gets_returned_dispatcher_once() {
    let handler = Arc::new(Handler::default());
    let seen = Arc::new(Mutex::new(Vec::<Arc<Dispatcher>>::new()));
    let received = seen.clone();
    let (dispatcher, _closer) = hand_off(config(&handler), None, move |d, _| received.lock().unwrap().push(d));
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 1);
    assert!(Arc::ptr_eq(&seen[0], &dispatcher));
}

#[test]
fn hook_dispatcher_lists_handler_tool() {
    let handler = Arc::new(Handler::default());
    let seen = Arc::new(Mutex::new(None));
    let received = seen.clone();
    let (_dispatcher, _closer) = hand_off(config(&handler), None, move |d, capability| {
        *received.lock().unwrap() = Some((d, AuthenticatedLane::manager_session(&capability)));
    });
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}})).unwrap()).unwrap();
    let guard = seen.lock().unwrap();
    let (dispatcher, lane) = guard.as_ref().unwrap();
    let response = dispatcher.handle_authenticated(&request, lane)
        .expect("an id-bearing request is answered");
    let ResponsePayload::Result(result) = response.payload else { panic!("tools/list must succeed") };
    let result = serving_lib::to_sj(result);
    assert!(result["tools"].as_array().unwrap().iter().any(|tool| tool["name"] == "moot_community_probe"));
}

#[test]
fn hook_signal_stops_when_closer_closes() {
    let seen = Arc::new(Mutex::new(None));
    let received = seen.clone();
    let (_dispatcher, closer) = hand_off(ServerConfig::default_inmemory(), None, move |d, _| *received.lock().unwrap() = Some(d.stop_signal()));
    let signal = seen.lock().unwrap().take().unwrap();
    assert!(!signal.is_stopped());
    closer.close();
    assert!(signal.is_stopped());
}

#[test]
fn no_handler_still_calls_hook_once() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let received = seen.clone();
    let (dispatcher, _closer) = hand_off(ServerConfig::default_inmemory(), None, move |d, _| received.lock().unwrap().push(d));
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 1);
    assert!(Arc::ptr_eq(&seen[0], &dispatcher));
}
