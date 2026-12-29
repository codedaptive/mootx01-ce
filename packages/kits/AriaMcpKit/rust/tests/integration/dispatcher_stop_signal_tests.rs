// codechi:test rit
// Integration group: these open an in-memory estate, and wait on a real clock timeout or real threads.
use std::{sync::{Arc, mpsc}, thread, time::Duration};
use serde_json::json;
use aria_mcp::{community_handler::{AuthenticatedLane, ManagerLaneCapability}, dispatcher::Dispatcher, estate_registry::EstateRegistry, runtime::StopSignalCloser};
use serving_lib::{JSONRPCRequest, ResponsePayload};

fn dispatcher() -> Dispatcher {
    Dispatcher::new(EstateRegistry::new_inmemory(), "test", "1", "test", None)
}

#[test]
fn default_signal_stays_open() {
    let signal = dispatcher().stop_signal();
    assert!(!signal.is_stopped());
    assert!(!signal.wait_timeout(Duration::from_millis(10)));
}

#[test]
fn injected_signal_follows_closer() {
    let (closer, signal) = StopSignalCloser::new();
    let dispatcher = dispatcher().with_stop_signal(signal);
    assert!(!dispatcher.stop_signal().is_stopped());
    closer.close();
    assert!(dispatcher.stop_signal().is_stopped());
}

#[test]
fn concurrent_authenticated_lists_match() {
    let dispatcher = Arc::new(dispatcher());
    let (tx, rx) = mpsc::channel();
    let threads: Vec<_> = (0..4).map(|_| {
        let dispatcher = Arc::clone(&dispatcher);
        let tx = tx.clone();
        thread::spawn(move || {
            let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc":"2.0", "id":1, "method":"tools/list", "params":{}})).unwrap()).unwrap();
            let response = dispatcher.handle_authenticated(&request, &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()))
                .expect("an id-bearing request is answered");
            let ResponsePayload::Result(result) = response.payload else { panic!("tools/list must succeed") };
            let result = serving_lib::to_sj(result);
            tx.send(result["tools"].as_array().unwrap().iter().map(|tool| tool["name"].as_str().unwrap().to_owned()).collect::<Vec<_>>()).unwrap();
        })
    }).collect();
    let lists: Vec<_> = (0..4).map(|_| rx.recv_timeout(Duration::from_secs(10)).expect("all lists return")).collect();
    let expected = [
        "moot_confirm_memory", "moot_connection_proposals", "moot_drain_status", "moot_erase_memory",
        "moot_estate_status", "moot_fact_search", "moot_file_fact", "moot_file_memory",
        "moot_lens_cohesion", "moot_lens_contradiction", "moot_lens_drift", "moot_lens_keystones",
        "moot_lens_theme_weather", "moot_link_memories", "moot_list_lenses", "moot_memory_get",
        "moot_memory_list", "moot_memory_search", "moot_move_memory", "moot_read_journal",
        "moot_rebuild_status", "moot_recall_precise", "moot_retire_fact", "moot_review_fact",
        "moot_review_tunnel", "moot_timing_report", "moot_update_memory", "moot_withdraw_memory",
    ];
    for list in &lists { assert_eq!(list, &expected); }
    for thread in threads { thread.join().unwrap(); }
}
