// codechi:test rit
//! Tests: `estate_list`: paging, cursors and malformed pages.

use super::super::*;
use super::support::*;

#[test]
fn estate_list_exact_file_sends_wing_and_room() {
    // Production callers pass exact file locations (3 segments, no trailing slash).
    // estate_list must send wing="Agentic Memory" with the full location as room
    // and limit 200, then one batched moot_memory_get for the page's ids.
    let daemon = MockDaemon::alive(vec![
        (200, V2_LIST_RESP),
        (200, V2_GET_RESP),
    ]);
    let records = estate_list(&daemon, 4242, "harness-import/slug1/MEMORY.md").expect("list ok");
    assert_eq!(records.len(), 1, "must return 1 record after the batch get");
    assert_eq!(records[0].id, "m1");
    assert_eq!(records[0].location, "harness-import/slug1/MEMORY.md");
    assert_eq!(records[0].content, "Memory Index content");
    assert!(!records[0].is_superseded);

    let calls = daemon.calls.lock().unwrap();
    assert_eq!(calls.len(), 2, "must issue list then one batch get");
    let list_args = &calls[0]["params"]["arguments"];
    assert_eq!(calls[0]["params"]["name"], "moot_memory_list");
    assert_eq!(list_args["wing"], "Agentic Memory", "v2 file memories live in Agentic Memory wing");
    assert_eq!(list_args["room"], "harness-import/slug1/MEMORY.md", "exact file → full location as room");
    assert_eq!(list_args["limit"], 200, "always ask for the server maximum page");
    assert!(list_args.get("cursor").is_none(), "first page carries no cursor");
    assert!(list_args.get("location_prefix").is_none(), "no v1 location_prefix arg");
    let get_args = &calls[1]["params"]["arguments"];
    assert_eq!(calls[1]["params"]["name"], "moot_memory_get");
    assert_eq!(get_args["memory_ids"], json!(["m1"]), "batch form carries memory_ids");
    assert!(get_args.get("memory_id").is_none(), "batch form never sends the single-id key");
}

#[test]
fn estate_list_directory_prefix_omits_room() {
    // Directory-prefix callers pass a trailing-slash prefix.
    // estate_list must omit room and filter client-side by the normalized prefix.
    // Two list items: one matching, one from a different slug (filtered out).
    let list_resp = list_body(&["m1", "m2"], false, None);
    let get_resp = get_body(&[
        ("m1", "harness-import/slug1/MEMORY.md", "c1", "active"),
        ("m2", "harness-import/other-slug/notes.md", "c2", "active"),
    ]);
    let daemon = MockDaemon::alive(vec![
        (200, list_resp.as_str()),
        (200, get_resp.as_str()),
    ]);
    let records = estate_list(&daemon, 4242, "harness-import/slug1/").expect("list ok");
    // Only m1 matches the prefix "harness-import/slug1/" (m2 is other-slug).
    assert_eq!(records.len(), 1, "client-side filter must exclude non-matching locations");
    assert_eq!(records[0].id, "m1");

    let calls = daemon.calls.lock().unwrap();
    // list call + one batch get = 2 total
    assert_eq!(calls.len(), 2);
    let list_args = &calls[0]["params"]["arguments"];
    assert_eq!(calls[0]["params"]["name"], "moot_memory_list");
    assert_eq!(list_args["wing"], "Agentic Memory");
    // Directory prefix: no room filter.
    assert!(list_args.get("room").is_none(), "directory prefix must not send room");
    assert_eq!(calls[1]["params"]["arguments"]["memory_ids"], json!(["m1", "m2"]));
}

#[test]
fn estate_list_empty_prefix_returns_empty() {
    // Empty prefix must return empty without calling the daemon.
    let daemon = MockDaemon::alive(vec![]);
    let records = estate_list(&daemon, 4242, "").expect("empty prefix is Ok");
    assert_eq!(records.len(), 0);
    let calls = daemon.calls.lock().unwrap();
    assert_eq!(calls.len(), 0, "empty prefix must not call daemon");
}

#[test]
fn estate_list_leading_slash_normalized() {
    // Leading slash is normalized away before matching.
    let daemon = MockDaemon::alive(vec![
        (200, V2_LIST_RESP),
        (200, V2_GET_RESP),
    ]);
    let records = estate_list(&daemon, 4242, "/harness-import/slug1/MEMORY.md").expect("list ok");
    assert_eq!(records.len(), 1, "leading slash must be stripped before matching");
    let calls = daemon.calls.lock().unwrap();
    // Must still supply room = the normalized prefix (without leading slash).
    let list_args = &calls[0]["params"]["arguments"];
    assert_eq!(list_args["room"], "harness-import/slug1/MEMORY.md");
}

#[test]
fn estate_list_walks_every_page_and_batches_get() {
    // Two pages (200 + 7 ids), then ceil(207 / 50) = 5 get frames of at most 50 ids.
    let (ids, bodies) = two_page_run();
    let mut queue = vec![(200, PAGE1_FIXTURE), (200, PAGE2_FIXTURE)];
    queue.extend(bodies.iter().map(|b| (200, b.as_str())));
    let daemon = MockDaemon::alive(queue);

    let records = estate_list(&daemon, 4242, "harness-import/").expect("list ok");
    assert_eq!(records.len(), 207, "every id on every page becomes a record");
    let got: std::collections::HashSet<&str> = records.iter().map(|r| r.id.as_str()).collect();
    assert!(ids.iter().all(|id| got.contains(id.as_str())), "no id dropped across pages");

    let calls = daemon.calls.lock().unwrap();
    assert_eq!(calls.len(), 7, "2 list frames + 5 get frames");
    assert_eq!(calls[0]["params"]["name"], "moot_memory_list");
    assert!(calls[0]["params"]["arguments"].get("cursor").is_none(), "first page has no cursor");
    assert_eq!(calls[1]["params"]["name"], "moot_memory_list");
    assert_eq!(
        calls[1]["params"]["arguments"]["cursor"],
        fixture_next_cursor(PAGE1_FIXTURE),
        "second page continues from page1's next_cursor"
    );
    let get_frames: Vec<&Value> = calls.iter().filter(|c| c["params"]["name"] == "moot_memory_get").collect();
    assert_eq!(get_frames.len(), 5, "ceil(207 / 50) get frames");
    let lens: Vec<usize> = get_frames.iter()
        .map(|c| c["params"]["arguments"]["memory_ids"].as_array().expect("memory_ids array").len())
        .collect();
    assert_eq!(lens, [50, 50, 50, 50, 7]);
    assert!(lens.iter().all(|n| *n <= 50), "no get frame carries more than 50 ids");
    assert_eq!(get_frames[0]["params"]["arguments"]["memory_ids"], json!(ids[..50]), "first chunk is page1's first 50 ids in order");
}

#[test]
fn estate_list_parses_v2_fixture_envelope() {
    // The recorded list fixture (two rows) drives estate_list through the mock;
    // the batch get answers with the recorded get fixture's record for the
    // first id plus a synthesized record for the second (no recorded get
    // exists for it). Assertions are on the returned EstateRecord.
    let ids = fixture_page_ids(LIST_FIXTURE);
    assert_eq!(ids.len(), 2);
    let recorded: Value = serde_json::from_str(GET_FIXTURE).expect("fixture must parse");
    let recorded_item = recorded.pointer("/result/structuredContent/data/memories/0").expect("record").clone();
    assert_eq!(recorded_item["memory_id"], ids[0], "get fixture answers the list fixture's first id");
    let batch = json!({"jsonrpc": "2.0", "id": 1, "result": {"structuredContent": {"data": {"memories": [
        recorded_item,
        {"memory_id": ids[1], "placement": {"wing": "Agentic Memory", "room": "harness-import/testslug/second.md"}, "content": "second", "event_time": "2026-09-09T00:00:00Z", "state": "active"}
    ]}, "surface_version": "v2", "tool": "moot_memory_get"}, "isError": false}}).to_string();
    let daemon = MockDaemon::alive(vec![(200, LIST_FIXTURE), (200, batch.as_str())]);

    let records = estate_list(&daemon, 4242, "harness-import/").expect("list ok");
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].id, "23dcd969-47eb-412b-854f-8ca8eccb5ac3");
    assert_eq!(records[0].location, "harness-import/testslug/notes.md");
    assert_eq!(records[0].content, "# Notes for testslug");
    assert!(!records[0].is_superseded);
    assert_eq!(records[1].id, ids[1]);
    let calls = daemon.calls.lock().unwrap();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0]["params"]["arguments"]["limit"], 200);
    assert_eq!(calls[1]["params"]["arguments"]["memory_ids"], json!(ids));
}

#[test]
fn estate_list_stale_cursor_gives_up_after_three_restarts() {
    // Four stale answers in a row: three restarts, then the refusal is returned.
    let daemon = MockDaemon::alive(vec![
        (200, CURSOR_STALE_FRAME),
        (200, CURSOR_STALE_FRAME),
        (200, CURSOR_STALE_FRAME),
        (200, CURSOR_STALE_FRAME),
    ]);
    let err = estate_list(&daemon, 4242, "harness").expect_err("must give up");
    assert!(matches!(err, DaemonCallError::Refused { ref code, .. } if code == "cursor_stale"));
    assert_eq!(call_names(&daemon).len(), 4, "initial attempt plus three restarts");
}

#[test]
fn estate_list_malformed_page_is_an_error_not_empty() {
    // A 200 body without data.memories / data.has_more is a malformed page.
    let daemon = MockDaemon::alive(vec![(200, r#"{"result":{"content":[{"text":""}]}}"#)]);
    assert_eq!(
        estate_list(&daemon, 4242, "harness"),
        Err(DaemonCallError::Transport("malformed page".to_string()))
    );
}

#[test]
fn estate_list_has_more_without_next_cursor_is_an_error_not_a_truncated_wing() {
    // has_more true and no next_cursor: the rest of the wing is unreachable.
    // The pages read so far are never returned as the whole wing.
    let page = r##"{"result":{"isError":false,"structuredContent":{"surface_version":"v2","tool":"moot_memory_list","data":{"memories":[{"memory_id":"a1","fetch":{"tool":"moot_memory_get","arguments":{"memory_id":"a1"}}}],"has_more":true,"revision":"r"}},"content":[]}}"##;
    let daemon = MockDaemon::alive(vec![(200, page)]);
    assert_eq!(
        estate_list(&daemon, 4242, "harness"),
        Err(DaemonCallError::Transport("malformed page".to_string()))
    );
    assert_eq!(daemon.calls.lock().unwrap().len(), 1, "no get is attempted on an incomplete listing");
}

#[test]
fn estate_list_repeated_cursor_is_an_error_not_a_truncated_wing() {
    // Two pages that hand back the same cursor: the second page cannot be walked past.
    let page1 = r##"{"result":{"isError":false,"structuredContent":{"surface_version":"v2","tool":"moot_memory_list","data":{"memories":[{"memory_id":"a1","fetch":{"tool":"moot_memory_get","arguments":{"memory_id":"a1"}}}],"has_more":true,"next_cursor":"c1","revision":"r"}},"content":[]}}"##;
    let page2 = r##"{"result":{"isError":false,"structuredContent":{"surface_version":"v2","tool":"moot_memory_list","data":{"memories":[{"memory_id":"a2","fetch":{"tool":"moot_memory_get","arguments":{"memory_id":"a2"}}}],"has_more":true,"next_cursor":"c1","revision":"r"}},"content":[]}}"##;
    let daemon = MockDaemon::alive(vec![(200, page1), (200, page2)]);
    assert_eq!(
        estate_list(&daemon, 4242, "harness"),
        Err(DaemonCallError::Transport("malformed page".to_string()))
    );
    let calls = daemon.calls.lock().unwrap();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[1]["params"]["arguments"]["cursor"], "c1");
}

#[test]
fn estate_list_alternating_cursor_is_an_error_not_an_infinite_loop() {
    // c1, c2, c1: the third page repeats the FIRST cursor, not the one
    // immediately before it. A server alternating between two cursors
    // must not spin this client forever — every cursor seen is tracked,
    // not just the most recent one.
    let page1 = r##"{"result":{"isError":false,"structuredContent":{"surface_version":"v2","tool":"moot_memory_list","data":{"memories":[{"memory_id":"a1","fetch":{"tool":"moot_memory_get","arguments":{"memory_id":"a1"}}}],"has_more":true,"next_cursor":"c1","revision":"r"}},"content":[]}}"##;
    let page2 = r##"{"result":{"isError":false,"structuredContent":{"surface_version":"v2","tool":"moot_memory_list","data":{"memories":[{"memory_id":"a2","fetch":{"tool":"moot_memory_get","arguments":{"memory_id":"a2"}}}],"has_more":true,"next_cursor":"c2","revision":"r"}},"content":[]}}"##;
    let page3 = r##"{"result":{"isError":false,"structuredContent":{"surface_version":"v2","tool":"moot_memory_list","data":{"memories":[{"memory_id":"a3","fetch":{"tool":"moot_memory_get","arguments":{"memory_id":"a3"}}}],"has_more":true,"next_cursor":"c1","revision":"r"}},"content":[]}}"##;
    let daemon = MockDaemon::alive(vec![(200, page1), (200, page2), (200, page3)]);
    assert_eq!(
        estate_list(&daemon, 4242, "harness"),
        Err(DaemonCallError::Transport("malformed page".to_string()))
    );
    let calls = daemon.calls.lock().unwrap();
    assert_eq!(calls.len(), 3, "the loop must stop at the third page, not spin forever");
    assert_eq!(calls[1]["params"]["arguments"]["cursor"], "c1");
    assert_eq!(calls[2]["params"]["arguments"]["cursor"], "c2");
}
