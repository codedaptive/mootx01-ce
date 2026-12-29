// codechi:test zut
use crate::stub_rig::{raw_log, StubRig, BARRIER_B};
use serde_json::json;

#[test]
fn cr_only_line_gets_no_reply_and_reaches_no_backend() {
    for (label, line) in [("one-cr", "\r"), ("two-cr", "\r\r")] {
        let rig = StubRig::new(&format!("cr-only {label}"));
        let responses = rig.drive(&[line]);

        assert!(responses.is_empty(), "{label}: no reply expected, got {responses:?}");
        assert!(rig.lines_received_by_a().is_empty(), "{label}: backend A received a line");
        assert!(rig.lines_received_by_b().is_empty(), "{label}: backend B received a line");
    }
}

#[test]
fn crlf_frame_is_forwarded_without_cr_and_answered() {
    let request = r#"{"jsonrpc":"2.0","id":43,"method":"initialize","params":{}}"#;
    let rig = StubRig::new("crlf-frame");
    let responses = rig.drive(&[format!("{request}\r").as_str()]);

    assert_eq!(responses.len(), 1, "one reply expected: {responses:?}");
    assert_eq!(responses[0]["id"], json!(43));
    assert_eq!(responses[0]["result"]["echo"], json!(43));
    assert_eq!(rig.lines_received_by_a(), vec![request.to_string()]);
    assert!(!raw_log(&rig.log_a).contains(&b'\r'), "backend A received a CR");
}

#[test]
fn unterminated_final_line_is_stripped_of_cr() {
    let request = r#"{"jsonrpc":"2.0","id":44,"method":"initialize","params":{}}"#;
    let frame = "{\"jsonrpc\":\"2.0\",\"id\":45,\r\"method\":\"initialize\",\"params\":{}}";
    let rows: [(&str, String, Option<i64>, String); 4] = [
        ("unterminated cr-only", "\r\r".to_string(), None, format!("{BARRIER_B}\n")),
        (
            "unterminated request",
            format!("{request}\r"),
            Some(44),
            format!("{BARRIER_B}\n{request}\n"),
        ),
        (
            "unterminated request no-cr",
            request.to_string(),
            Some(44),
            format!("{BARRIER_B}\n{request}\n"),
        ),
        (
            "unterminated inner-cr",
            format!("{frame}\r\r"),
            Some(45),
            format!("{BARRIER_B}\n{frame}\n"),
        ),
    ];
    for (label, tail, reply_id, log_suffix) in rows {
        let rig = StubRig::new(label);
        let (before, after) = rig.drive_with_tail(&[], &tail);
        assert!(before.is_empty(), "{label}: {before:?}");
        match reply_id {
            Some(id) => {
                assert_eq!(after.len(), 1, "{label}: one reply expected: {after:?}");
                assert_eq!(after[0]["id"], json!(id), "{label}: reply id");
                assert_eq!(after[0]["result"]["echo"], json!(id), "{label}: reply echo");
            }
            None => {
                assert!(after.is_empty(), "{label}: no reply expected, got {after:?}");
                assert!(rig.lines_received_by_b().is_empty(), "{label}: tail reached backend B");
                assert!(!raw_log(&rig.log_b).contains(&b'\r'), "{label}: backend B received a CR");
            }
        }
        assert!(
            raw_log(&rig.log_b).ends_with(log_suffix.as_bytes()),
            "{label}: backend B log must end with {log_suffix:?}"
        );
    }
}
