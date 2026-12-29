// codechi:test zut
use super::super::*;

// ── serialize_stdout: nested sorted keys, slashes unescaped ───────────────

#[test]
fn serialize_stdout_recursive_sort_and_unescaped_slashes() {
    let v = serde_json::json!({
        "z": {"b": 2, "a": 1},
        "a": {"url": "http://foo/bar"},
        "m": 42
    });
    let s = serialize_stdout(&v);
    // Outer keys: a, m, z (sorted).
    // Inner z: a, b (sorted).
    // Slashes in URL: must not be escaped.
    assert_eq!(
        s,
        r#"{"a":{"url":"http://foo/bar"},"m":42,"z":{"a":1,"b":2}}"#
    );
}
