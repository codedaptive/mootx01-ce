// codechi:test rit
//! commands/query/tests.rs — `parse_kv_args` and the argv-level shared vector.

use super::parse_kv_args::parse_kv_args;
use support::args;

mod support;

// ─── argument parsing ───

#[test]
fn kv_args_parse_json_and_strings() {
    let v = parse_kv_args(&args(&["--limit", "5", "--wing", "work", "--flag", "true"])).unwrap();
    assert_eq!(v["limit"], 5);
    assert_eq!(v["wing"], "work");
    assert_eq!(v["flag"], true);
}

#[test]
fn kv_args_reject_bare_value() {
    // A positional arg without "--" prefix is a usage error.
    assert!(parse_kv_args(&args(&["oops"])).is_err());
}

// ─── conformance vectors ───
// Shared argv-level vector: apps/mootx01/Tests/Fixtures/query_tool_arguments.json.

#[test]
fn kv_args_leading_separator_is_skipped() {
    // ["--", "--key", "value"] → {"key": "value"}: the leading separator
    // is skipped, never an empty key.
    let v = parse_kv_args(&args(&["--", "--key", "value"])).unwrap();
    assert_eq!(v["key"], "value");
    assert!(v.get("").is_none(), "leading '--' must not insert empty key");
}

#[test]
fn kv_args_lone_separator_yields_empty_object() {
    // ["--"] → {} (nothing to parse after the separator)
    let v = parse_kv_args(&args(&["--"])).unwrap();
    assert!(v.as_object().unwrap().is_empty(), "lone '--' must yield {{}}");
}

#[test]
fn kv_args_non_leading_bare_separator_is_rejected() {
    // ["--key", "val", "--"] → error: non-leading "--" is a usage error.
    // This prevents silent swallowing of the argument after the second "--".
    assert!(
        parse_kv_args(&args(&["--key", "val", "--"])).is_err(),
        "non-leading '--' must be an error"
    );
}

#[test]
fn kv_args_flag_style_trailing_key_is_true() {
    // ["--key"] → {"key": true} (flag-style, no value token follows).
    let v = parse_kv_args(&args(&["--key"])).unwrap();
    assert_eq!(v["key"], true, "--key alone must parse as flag (true)");
}

#[test]
fn kv_args_flag_style_followed_by_another_flag() {
    // ["--verbose", "--limit", "5"] → {"verbose": true, "limit": 5}
    // When the next token starts with "--", current key is a flag.
    let v = parse_kv_args(&args(&["--verbose", "--limit", "5"])).unwrap();
    assert_eq!(v["verbose"], true, "--verbose must be a flag");
    assert_eq!(v["limit"], 5);
}

#[test]
fn kv_args_separator_then_flag_style() {
    // ["--", "--key"] → {"key": true} (separator skipped, then flag-style)
    let v = parse_kv_args(&args(&["--", "--key"])).unwrap();
    assert_eq!(v["key"], true, "flag after separator must parse as true");
}

/// The argv-level shared vector (`apps/mootx01/Tests/Fixtures/
/// query_tool_arguments.json`):
/// `cli::parse` then `parse_kv_args` give each case's verb, --db, --json
/// and tool arguments, or refuse it.
#[test]
fn query_argv_matches_the_shared_vector() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/Fixtures/query_tool_arguments.json");
    let fixture: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("shared vector")).expect("JSON");
    for case in fixture["cases"].as_array().expect("cases") {
        let argv: Vec<String> = std::iter::once("query".to_string())
            .chain(case["argv"].as_array().unwrap().iter().map(|a| a.as_str().unwrap().to_string()))
            .collect();
        let parsed = crate::cli::parse(&argv);
        let outcome = match parsed {
            Ok(crate::cli::Command::Query { verb, db, json, args }) => {
                parse_kv_args(&args).map(|arguments| (verb, db, json, arguments))
            }
            Ok(other) => panic!("{argv:?} parsed as {other:?}"),
            Err(e) => Err(e.0),
        };
        if case["error"].as_bool() == Some(true) {
            assert!(outcome.is_err(), "{argv:?} must be refused: {outcome:?}");
            continue;
        }
        let (verb, db, json, arguments) = outcome.unwrap_or_else(|e| panic!("{argv:?}: {e}"));
        assert_eq!(verb, case["verb"].as_str().unwrap(), "{argv:?}");
        assert_eq!(db.as_deref(), case["db"].as_str(), "{argv:?}");
        assert_eq!(json, case["json"].as_bool().unwrap(), "{argv:?}");
        assert_eq!(arguments, case["arguments"], "{argv:?}");
    }
}

#[test]
fn kv_args_separator_then_kv_pairs() {
    // ["--", "--a", "1", "--b", "hello"] → {"a": 1, "b": "hello"}
    let v = parse_kv_args(&args(&["--", "--a", "1", "--b", "hello"])).unwrap();
    assert_eq!(v["a"], 1);
    assert_eq!(v["b"], "hello");
}
