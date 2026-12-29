// codechi:test zit
// Tests of decode_job's refusal of a missing or non-object `extensions` (QUEUEKIT_SPEC I-6).

use super::*;

fn wire(extensions: Option<&str>) -> Vec<u8> {
    let ext = extensions.map(|e| format!(r#","extensions":{e}"#)).unwrap_or_default();
    format!(
        r#"{{"id":"j1","stream_id":"s","submitted_at":{{"physical_time":1,"logical_count":0,"node_id":1}},"priority":50,"payload":"cA"{ext}}}"#
    )
    .into_bytes()
}

/// `extensions` is required and must be an object (QUEUEKIT_SPEC I-6): a job
/// file without it, or with any other JSON value there, is refused, never read
/// as an empty map. The Filesystem drain then isolates it (B-6).
#[test]
fn decode_job_refuses_missing_or_non_object_extensions() {
    for (label, ext) in [("missing", None), ("null", Some("null")), ("array", Some("[1]")), ("string", Some(r#""x""#))] {
        assert!(decode_job(&wire(ext)).is_err(), "{label} extensions must be refused");
    }
    let job = decode_job(&wire(Some(r#"{"k":"v"}"#))).expect("an object decodes");
    assert_eq!(job.extensions.get("k").and_then(|v| v.as_str()), Some("v"));
    let empty = decode_job(&wire(Some("{}"))).expect("an empty object decodes");
    assert!(empty.extensions.is_empty());
}
