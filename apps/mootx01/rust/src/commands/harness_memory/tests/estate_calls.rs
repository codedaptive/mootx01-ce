// codechi:test zit
//! Tests: Frame shape and parsing of `estate_file`, `estate_get` and `estate_get_batch`.

use super::super::*;
use super::support::*;

// ── Frame shape tests — every estate_* helper sends the correct ARIA tool ──
//
// These tests guard against a helper sending the wrong ARIA tool name.
// If a helper is changed to use a wrong tool name, these tests catch it immediately.

#[test]
fn estate_file_sends_moot_file_memory_frame() {
    let daemon = MockDaemon::alive(vec![
        (200, r#"{"result":{"content":[{"text":"ok"}]}}"#),
    ]);
    let result = estate_file(
        &daemon, 4242,
        "harness/test-slug/note.md",
        "hello world",
        "test subject line",
        "2026-08-07T00:00:00Z",
        "prose",
    );
    assert!(result.is_ok());
    let calls = daemon.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    let args = &calls[0]["params"]["arguments"];
    assert_eq!(calls[0]["params"]["name"], "moot_file_memory");
    assert_eq!(args["location"], "harness/test-slug/note.md");
    assert_eq!(args["content"], "hello world");
    assert_eq!(args["subject"], "test subject line");
    assert_eq!(args["event_time"], "2026-08-07T00:00:00Z");
    assert_eq!(args["kind"], "prose");
    // No "command" arg — drift guard.
    assert!(args.get("command").is_none(), "no command arg");
}

#[test]
fn estate_get_sends_moot_memory_get_frame() {
    // estate_get must send moot_memory_get with the correct key and parse
    // placement.room as location, plus state="superseded" → is_superseded=true.
    let get_resp = r##"{"result":{"structuredContent":{"data":{"memories":[{"memory_id":"m1","placement":{"wing":"Agentic Memory","room":"harness-import/slug1/MEMORY.md"},"content":"Index content","event_time":"2026-09-09T00:00:00Z","state":"superseded"}]},"surface_version":"v2","tool":"moot_memory_get"},"isError":false}}"##;
    let daemon = MockDaemon::alive(vec![(200, get_resp)]);
    let record = estate_get(&daemon, 4242, "m1").expect("call ok").expect("must return a record");
    assert_eq!(record.id, "m1");
    assert_eq!(record.location, "harness-import/slug1/MEMORY.md", "location from placement.room");
    assert_eq!(record.content, "Index content");
    assert!(record.is_superseded, "state=superseded → is_superseded=true");
    let calls = daemon.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["params"]["name"], "moot_memory_get");
    // The arg key is memory_id.
    assert_eq!(calls[0]["params"]["arguments"]["memory_id"], "m1");
    assert!(calls[0]["params"]["arguments"].get("id").is_none(), "no legacy id arg");
}

#[test]
fn estate_get_none_on_memory_not_found_and_err_on_other_refusals() {
    // memory_not_found is the daemon's answer for an unknown or superseded id: no row.
    let daemon = MockDaemon::alive(vec![(200, MEMORY_NOT_FOUND_FRAME)]);
    assert_eq!(estate_get(&daemon, 4242, "gone"), Ok(None));
    // Any other refusal is an error the caller must see.
    let daemon = MockDaemon::alive(vec![(200, ESTATE_UNAVAILABLE_FRAME)]);
    assert_eq!(
        estate_get(&daemon, 4242, "m1"),
        Err(DaemonCallError::Refused { code: "estate_unavailable".into(), message: "estate unavailable".into() })
    );
    // A top-level JSON-RPC error object is a refusal with code rpc_error.
    let daemon = MockDaemon::alive(vec![(200, RPC_ERROR_BODY)]);
    assert_eq!(
        estate_get(&daemon, 4242, "m1"),
        Err(DaemonCallError::Refused { code: "rpc_error".into(), message: "unknown memory_id".into() })
    );
    // Transport failures stay transport failures.
    let daemon = MockDaemon::alive(vec![(500, "internal error")]);
    assert!(matches!(estate_get(&daemon, 4242, "m1"), Err(DaemonCallError::Transport(_))));
}

#[test]
fn estate_get_parses_v2_fixture_envelope() {
    // The recorded moot_memory_get body drives estate_get through the mock.
    let daemon = MockDaemon::alive(vec![(200, GET_FIXTURE)]);
    let record = estate_get(&daemon, 4242, "23dcd969-47eb-412b-854f-8ca8eccb5ac3")
        .expect("call ok")
        .expect("fixture holds one record");
    assert_eq!(record.id, "23dcd969-47eb-412b-854f-8ca8eccb5ac3");
    assert_eq!(record.location, "harness-import/testslug/notes.md", "location from placement.room");
    assert_eq!(record.content, "# Notes for testslug");
    assert!(!record.is_superseded, "state=active");
    let calls = daemon.calls.lock().unwrap();
    assert_eq!(calls[0]["params"]["arguments"]["memory_id"], "23dcd969-47eb-412b-854f-8ca8eccb5ac3");
}

#[test]
fn estate_get_batch_reports_missing_records_instead_of_dropping_them() {
    // Two ids asked, one record answered: the missing id is named, never dropped.
    let one = get_body(&[("a", "harness-import/slug/a.md", "a", "active")]);
    let daemon = MockDaemon::alive(vec![(200, one.as_str())]);
    let err = estate_get_batch(&daemon, 4242, &["a".to_string(), "b".to_string()]).expect_err("short batch is an error");
    match err {
        DaemonCallError::Refused { code, message } => {
            assert_eq!(code, "memory_not_found");
            assert!(message.contains("missing: b"), "message was: {message}");
        }
        other => panic!("expected Refused, got {other:?}"),
    }
}
