// codechi:test rit
//! view_range in its string and array forms, its reply vectors and its edge forms.

use std::collections::BTreeMap;
use serving_lib::{JSONRPCError, JsonValue};
use locus_kit::adjectives::AdjectiveSensitivity;
use crate::test_support::SelectedV2Session;

use super::support::{
    call, create_file, create_through_call, expect_ok, expect_refusal, is_error, memory_call, seed_memory_file,
    session_with_memory, text, with_memory_enabled,
};

// ---------------------------------------------------------------------------
// view_range: string and array forms
// ---------------------------------------------------------------------------

/// view_range as "start,end" string slices to the requested line window.
#[test]
fn view_range_string_slices_lines() {
    with_memory_enabled(|registry| {
        seed_memory_file(
            registry,
            "range.txt",
            "line 1\nline 2\nline 3\nline 4\nline 5",
            AdjectiveSensitivity::Normal,
        );
        let result = call(
            "memory",
            &args! {
                "command" => "view",
                "path" => "/memories/range.txt",
                "view_range" => "2,4"
            },
            registry,
        );
        let t = text(&result);
        assert!(!is_error(&result), "view with view_range must succeed; got: {t}");
        assert!(t.contains("line 2"), "line 2 must be present; got: {t}");
        assert!(t.contains("line 4"), "line 4 must be present; got: {t}");
        assert!(!t.contains("line 1"), "line 1 must be excluded; got: {t}");
        assert!(!t.contains("line 5"), "line 5 must be excluded; got: {t}");
        // Line numbers must start at 2, not 1 (startOffset carried through).
        assert!(t.contains("     2\t"), "line numbers must start at 2; got: {t}");
    });
}

/// view_range as [start, end] integer array slices to the requested window.
#[test]
fn view_range_array_slices_lines() {
    with_memory_enabled(|registry| {
        seed_memory_file(
            registry,
            "range_arr.txt",
            "alpha\nbeta\ngamma\ndelta",
            AdjectiveSensitivity::Normal,
        );
        // Pass as a JSON array. The args! macro wraps via serde_json::json!,
        // so [3, -1] produces an Array([Integer(3), Integer(-1)]).
        let mut a = BTreeMap::new();
        a.insert("command".to_string(), JsonValue::try_from(serde_json::json!("view")).unwrap());
        a.insert("path".to_string(), JsonValue::try_from(serde_json::json!("/memories/range_arr.txt")).unwrap());
        a.insert(
            "view_range".to_string(),
            JsonValue::Array(vec![
                JsonValue::Integer(3),
                JsonValue::Integer(-1),
            ]),
        );
        let result = call("memory", &a, registry);
        let t = text(&result);
        assert!(!is_error(&result), "view with array view_range must succeed; got: {t}");
        assert!(t.contains("gamma"), "gamma (line 3) must be present; got: {t}");
        assert!(t.contains("delta"), "delta (line 4, EOF) must be present; got: {t}");
        assert!(!t.contains("alpha"), "alpha must be excluded; got: {t}");
        assert!(!t.contains("beta"), "beta must be excluded; got: {t}");
        // Line numbers must start at 3.
        assert!(t.contains("     3\t"), "line numbers must start at 3; got: {t}");
    });
}

/// The refusal for a view_range whose two elements are not both integers.
const REFUSED_RANGE: &str = "Error: Invalid `view_range` parameter: elements must be integers";
/// The view header for `/memories/t.txt`, the file the view_range vectors read.
const HEADER6: &str = "Here's the content of /memories/t.txt with line numbers:\n";

fn whole6() -> String { format!("{HEADER6}     1\ta\n     2\tb\n     3\tc") }
fn lines23() -> String { format!("{HEADER6}     2\tb\n     3\tc") }

// --- view_range ---

#[test]
fn view_range_reply() {
    use JsonValue::{Array, Double, Integer};
    let s = |v: &str| JsonValue::String(v.to_string());
    // (label, view_range, refused, expected text)
    let cases: Vec<(&str, JsonValue, bool, String)> = vec![
        ("string \"1,-5\" is an empty slice", s("1,-5"), false, HEADER6.to_string()),
        ("array [1,-5] is an empty slice", Array(vec![Integer(1), Integer(-5)]), false, HEADER6.to_string()),
        ("string \"3,2\" is an empty slice", s("3,2"), false, HEADER6.to_string()),
        ("array [3,2] is an empty slice", Array(vec![Integer(3), Integer(2)]), false, HEADER6.to_string()),
        ("string \"2,3\" shows lines 2 to 3", s("2,3"), false, lines23()),
        ("array [2,3] shows lines 2 to 3", Array(vec![Integer(2), Integer(3)]), false, lines23()),
        ("array [2,-1] shows lines 2 to 3", Array(vec![Integer(2), Integer(-1)]), false, lines23()),
        ("string \"4,-1\" shows the whole file", s("4,-1"), false, whole6()),
        ("array [4,-1] shows the whole file", Array(vec![Integer(4), Integer(-1)]), false, whole6()),
        ("string \"10,x\" is refused", s("10,x"), true, REFUSED_RANGE.to_string()),
        ("array [10,\"x\"] is refused", Array(vec![Integer(10), s("x")]), true, REFUSED_RANGE.to_string()),
        ("array [1.0,2] is refused", Array(vec![Double(1.0), Integer(2)]), true, REFUSED_RANGE.to_string()),
        ("string \"1,\" is refused", s("1,"), true, REFUSED_RANGE.to_string()),
        ("string \",2\" is refused", s(",2"), true, REFUSED_RANGE.to_string()),
        ("string \"5\" shows the whole file", s("5"), false, whole6()),
        ("array [1] shows the whole file", Array(vec![Integer(1)]), false, whole6()),
        ("array [1,2,3] shows the whole file", Array(vec![Integer(1), Integer(2), Integer(3)]), false, whole6()),
        ("array [Int64.max,-1] shows the whole file", Array(vec![Integer(i64::MAX), Integer(-1)]), false, whole6()),
        ("array [1,Int64.max] shows the whole file", Array(vec![Integer(1), Integer(i64::MAX)]), false, whole6()),
    ];
    with_memory_enabled(|registry| {
        create_file(registry, "/memories/t.txt", "a\nb\nc");
        let mut failures = Vec::new();
        for (label, range, refused, expected) in cases {
            let mut a: BTreeMap<String, JsonValue> = args! {"command" => "view", "path" => "/memories/t.txt"};
            a.insert("view_range".to_string(), range);
            let r = call("memory", &a, registry);
            if is_error(&r) != refused || text(&r) != expected {
                failures.push(format!("{label}: isError {} text {:?}", is_error(&r), text(&r)));
            }
        }
        assert!(failures.is_empty(), "view_range vectors failed:\n{}", failures.join("\n"));
    });
}

/// A session whose default estate holds `/memories/t.txt` with "a\nb\nc".
fn session_with_t_txt() -> SelectedV2Session {
    let session = session_with_memory();
    create_through_call(&session, "/memories/t.txt", "a\nb\nc");
    session
}

/// A view of `/memories/t.txt` with the given `view_range`, through `tools/call`.
fn view_with_range(
    session: &SelectedV2Session,
    range: JsonValue,
) -> Result<serde_json::Value, JSONRPCError> {
    let mut a: BTreeMap<String, JsonValue> = args! {"command" => "view", "path" => "/memories/t.txt"};
    a.insert("view_range".to_string(), range);
    memory_call(session, &a)
}

// --- view_range edge forms: a negative end, a non-integer end, Int64.max start ---

#[test]
fn view_range_trap_string_one_to_minus_five() {
    let session = session_with_t_txt();
    let reply = expect_ok(
        view_with_range(&session, JsonValue::String("1,-5".to_string())),
        "view_range \"1,-5\"",
    );
    assert_eq!(text(&reply), HEADER6, "the empty slice replies with the header only");
}

#[test]
fn view_range_trap_array_one_to_minus_five() {
    let session = session_with_t_txt();
    let reply = expect_ok(
        view_with_range(&session, JsonValue::Array(vec![JsonValue::Integer(1), JsonValue::Integer(-5)])),
        "view_range [1,-5]",
    );
    assert_eq!(text(&reply), HEADER6, "the empty slice replies with the header only");
}

#[test]
fn view_range_trap_array_non_integer_end() {
    let session = session_with_t_txt();
    let reply = view_with_range(
        &session,
        JsonValue::Array(vec![JsonValue::Integer(10), JsonValue::String("x".to_string())]),
    )
    .expect("view must not be a JSON-RPC error");
    expect_refusal(&reply, REFUSED_RANGE);
}

#[test]
fn view_range_trap_array_max_start() {
    let session = session_with_t_txt();
    let reply = expect_ok(
        view_with_range(&session, JsonValue::Array(vec![JsonValue::Integer(i64::MAX), JsonValue::Integer(-1)])),
        "view_range [Int64.max, -1]",
    );
    assert_eq!(text(&reply), whole6(), "the whole file");
}
