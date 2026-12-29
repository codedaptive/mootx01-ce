// codechi:test zit
//! unit.rs — pure-logic tests for the Rust bridge: config decode, classify, translate, stats.

use moot_bridge::config::{ConfigError, BridgeConfig, ResultFormat, VerbMap};
use moot_bridge::bridge::{BridgeCallType, BridgeServer};
use serde_json::{json, Value};
use moot_bridge::backend::BackendCommand;
use std::collections::BTreeMap;

// MARK: - Config

#[test]
fn minimal_config_decodes() {
    let json = r#"
    {
      "backendA": {
        "name": "mempalace",
        "command": "mempalace-mcp --palace /tmp/x",
        "verbMap": {
          "write": "mempalace_add_drawer",
          "query": "mempalace_search",
          "constantArgs": { "wing": "scratch", "room": "notes" },
          "resultFormat": { "kind": "jsonObjects", "contentKey": "text" }
        }
      },
      "backendB": {
        "name": "mootx01",
        "command": "mootx01 serve",
        "verbMap": {
          "write": "moot_file_memory",
          "query": "moot_memory_search",
          "constantArgs": { "wing": "scratch", "location": "notes" },
          "resultFormat": { "kind": "mootText" }
        }
      },
      "primary": "mempalace"
    }"#;
    let config = BridgeConfig::parse_str(json).expect("config decodes");
    assert_eq!(config.backend_a.name, "mempalace");
    assert_eq!(config.backend_b.name, "mootx01");
    assert_eq!(config.primary, "mempalace");
    assert_eq!(config.backend_a.verb_map.write, "mempalace_add_drawer");
    assert_eq!(
        config.backend_a.verb_map.constant_args.get("wing"),
        Some(&"scratch".to_string())
    );
    assert_eq!(
        config.backend_a.verb_map.result_format,
        ResultFormat::JsonObjects { id_key: None, content_key: "text".to_string() }
    );
    assert_eq!(
        config.backend_b.verb_map.constant_args.get("wing"),
        Some(&"scratch".to_string())
    );
    assert_eq!(
        config.backend_b.verb_map.constant_args.get("location"),
        Some(&"notes".to_string())
    );
    assert_eq!(config.backend_b.verb_map.result_format, ResultFormat::MootText);
}

#[test]
fn unknown_primary_rejected() {
    let json = r#"
    {
      "backendA": { "name": "a", "command": "x", "verbMap": { "write": "w", "query": "q" } },
      "backendB": { "name": "b", "command": "y", "verbMap": { "write": "w", "query": "q" } },
      "primary": "c"
    }"#;
    assert_eq!(
        BridgeConfig::parse_str(json),
        Err(ConfigError::UnknownPrimary("c".to_string()))
    );
}

#[test]
fn missing_write_verb_rejected() {
    let json = r#"
    {
      "backendA": { "name": "a", "command": "x", "verbMap": { "query": "q" } },
      "backendB": { "name": "b", "command": "y", "verbMap": { "write": "w", "query": "q" } },
      "primary": "a"
    }"#;
    assert_eq!(
        BridgeConfig::parse_str(json),
        Err(ConfigError::MissingField("verbMap.write".to_string()))
    );
}

// MARK: - Classify

fn moot_verbs() -> VerbMap {
    serde_json::from_str(r#"{ "write": "moot_file_memory", "query": "moot_memory_search" }"#).unwrap()
}

#[test]
fn write_tool_classifies_write() {
    assert_eq!(
        BridgeServer::classify_call("moot_file_memory", &moot_verbs()),
        Some(BridgeCallType::Write)
    );
}

#[test]
fn query_tool_classifies_query() {
    assert_eq!(
        BridgeServer::classify_call("moot_memory_search", &moot_verbs()),
        Some(BridgeCallType::Query)
    );
}

#[test]
fn unknown_tool_is_unclassifiable() {
    assert_eq!(BridgeServer::classify_call("moot_lens_drift", &moot_verbs()), None);
}

// MARK: - Translate

fn mempalace_verbs() -> VerbMap {
    let mut constant = BTreeMap::new();
    constant.insert("wing".to_string(), "scratch".to_string());
    constant.insert("room".to_string(), "notes".to_string());
    VerbMap {
        write: "mempalace_add_drawer".to_string(),
        query: "mempalace_search".to_string(),
        content_arg: "content".to_string(),
        query_arg: "query".to_string(),
        constant_args: constant,
        result_format: ResultFormat::JsonObjects { id_key: None, content_key: "text".to_string() },
        subject_arg: None,
    }
}

fn mootx01_verbs() -> VerbMap {
    let mut constant = BTreeMap::new();
    constant.insert("wing".to_string(), "scratch".to_string());
    constant.insert("location".to_string(), "notes".to_string());
    VerbMap {
        write: "moot_file_memory".to_string(),
        query: "moot_memory_search".to_string(),
        content_arg: "content".to_string(),
        query_arg: "query".to_string(),
        constant_args: constant,
        result_format: ResultFormat::MootText,
        subject_arg: Some("subject".to_string()),
    }
}

#[test]
fn write_translates_to_secondary_tool() {
    let client_call: Value = serde_json::from_str(
        r#"{"jsonrpc":"2.0","id":42,"method":"tools/call",
            "params":{"name":"mempalace_add_drawer",
                      "arguments":{"wing":"scratch","room":"notes","content":"hello bridge"}}}"#,
    )
    .unwrap();
    let out_str = BridgeServer::translate_call(
        Some(&client_call),
        BridgeCallType::Write,
        &mempalace_verbs(),
        &mootx01_verbs(),
        7,
    )
    .expect("translate yields a call");
    let out: Value = serde_json::from_str(&out_str).unwrap();
    // Fresh, disjoint id — never the client's 42.
    assert_eq!(out["id"], json!(7));
    assert_eq!(out["params"]["name"], json!("moot_file_memory"));
    assert_eq!(out["params"]["arguments"]["content"], json!("hello bridge"));
    assert_eq!(out["params"]["arguments"]["wing"], json!("scratch"));
    assert_eq!(out["params"]["arguments"]["location"], json!("notes"));
    // mootx01 requires a subject; the bridge derives it from the content.
    assert_eq!(out["params"]["arguments"]["subject"], json!("hello bridge"));
    // The primary-only constantArg room is NOT leaked to mootx01.
    assert!(out["params"]["arguments"].get("room").is_none());
}

#[test]
fn write_translates_reverse_direction() {
    let client_call: Value = serde_json::from_str(
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call",
            "params":{"name":"moot_file_memory",
                      "arguments":{"content":"reverse content","wing":"scratch","location":"notes"}}}"#,
    )
    .unwrap();
    let out_str = BridgeServer::translate_call(
        Some(&client_call),
        BridgeCallType::Write,
        &mootx01_verbs(),
        &mempalace_verbs(),
        3,
    )
    .expect("translate yields a call");
    let out: Value = serde_json::from_str(&out_str).unwrap();
    assert_eq!(out["params"]["name"], json!("mempalace_add_drawer"));
    assert_eq!(out["params"]["arguments"]["content"], json!("reverse content"));
    assert_eq!(out["params"]["arguments"]["wing"], json!("scratch"));
    assert_eq!(out["params"]["arguments"]["room"], json!("notes"));
}

#[test]
fn write_without_content_returns_none() {
    let client_call: Value = serde_json::from_str(
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call",
            "params":{"name":"mempalace_add_drawer","arguments":{"wing":"scratch","room":"notes"}}}"#,
    )
    .unwrap();
    assert!(BridgeServer::translate_call(
        Some(&client_call),
        BridgeCallType::Write,
        &mempalace_verbs(),
        &mootx01_verbs(),
        1,
    )
    .is_none());
}

/// A subject the client already gave under the secondary's key is carried
/// through unchanged rather than re-derived.
#[test]
fn write_carries_a_given_subject_through() {
    let client_call: Value = serde_json::from_str(
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call",
            "params":{"name":"mempalace_add_drawer",
                      "arguments":{"wing":"scratch","room":"notes","content":"body text","subject":"given"}}}"#,
    )
    .unwrap();
    let out: Value = serde_json::from_str(
        &BridgeServer::translate_call(Some(&client_call), BridgeCallType::Write, &mempalace_verbs(), &mootx01_verbs(), 2)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(out["params"]["arguments"]["subject"], json!("given"));
}

/// The derived subject is the first non-empty line, trimmed, cut to 120 scalars
/// (within mootx01's 120-cluster limit); empty content still yields a subject.
#[test]
fn derived_subject_shape() {
    assert_eq!(BridgeServer::derived_subject("\n  first line  \nsecond"), "first line");
    let long = "x".repeat(300);
    assert_eq!(BridgeServer::derived_subject(&long).chars().count(), BridgeServer::DERIVED_SUBJECT_LIMIT);
    assert_eq!(BridgeServer::derived_subject("   \n"), "memory");
}

/// The cut counts Unicode scalars, not grapheme clusters. "é" as e + U+0301 is one
/// cluster and two scalars, so an ASCII-only test cannot tell the two rules apart.
#[test]
fn derived_subject_cuts_on_scalars_not_graphemes() {
    let combining = "e\u{0301}".repeat(300);
    let derived = BridgeServer::derived_subject(&combining);
    assert_eq!(derived.chars().count(), BridgeServer::DERIVED_SUBJECT_LIMIT);
    // 120 scalars of a two-scalar cluster is 60 clusters; a cut by clusters
    // would have kept 120 clusters (240 scalars) instead.
    assert_eq!(derived.chars().count() / 2, BridgeServer::DERIVED_SUBJECT_LIMIT / 2);
    // A cluster is at least one scalar, so a 120-scalar cut also holds under a
    // 120-cluster limit.
    assert!(derived.chars().count() <= 120);
}

/// A mirrored write the secondary refused is a failure, never a completed
/// mirror: JSON-RPC errors and `isError` tool results both count.
#[test]
fn failed_tool_responses_are_recognised() {
    assert!(BridgeServer::is_failed_tool_response(r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32602,"message":"x"}}"#));
    assert!(BridgeServer::is_failed_tool_response(r#"{"jsonrpc":"2.0","id":1,"result":{"isError":true,"content":[]}}"#));
    assert!(!BridgeServer::is_failed_tool_response(r#"{"jsonrpc":"2.0","id":1,"result":{"isError":false,"content":[]}}"#));
    assert!(BridgeServer::is_failed_tool_response("not json"));
}

// MARK: - Bridge tool schemas

#[test]
fn set_primary_schema_shape() {
    let schema = BridgeServer::bridge_set_primary_schema();
    assert_eq!(schema["name"], json!("bridge_set_primary"));
    assert_eq!(schema["inputSchema"]["required"], json!(["backend"]));
}

#[test]
fn status_schema_shape() {
    let schema = BridgeServer::bridge_status_schema();
    assert_eq!(schema["name"], json!("bridge_status"));
    assert_eq!(schema["inputSchema"]["type"], json!("object"));
}

// MARK: - Stats

#[test]
fn latency_and_failure_accumulate() {
    use moot_bridge::stats::BridgeStats;
    let mut stats = BridgeStats::new();
    stats.record_latency(0.010, "mempalace.tools/call");
    stats.record_latency(0.020, "mempalace.tools/call");
    stats.record_latency(0.005, "mootx01.tools/call.mirror");
    stats.record_secondary_failure();
    let snap = stats.snapshot();
    // BTreeMap sorts: mempalace.* before mootx01.*
    assert_eq!(snap.series.len(), 2);
    assert_eq!(snap.series[0].label, "mempalace.tools/call");
    assert_eq!(snap.series[0].total_count, 2);
    assert!((snap.series[0].mean - 0.015).abs() < 1e-9);
    assert_eq!(snap.secondary_failure_count, 1);
}

// MARK: - Backend command parsing
//
// `BackendCommand::parse` turns a backend's launch command into a program, its
// arguments and env assignments. The vectors are V1-V24, in order. The tokenizer
// follows shell rules: separators are space, tab, LF and CR
// outside quotes; a backslash escapes outside quotes; single quotes are literal;
// double quotes escape only `"`, `\`, `$` and backtick; adjacent pieces join into
// one word. Leading NAME=VALUE words are env assignments, with NAME matching
// `[A-Za-z_][A-Za-z0-9_]*` and the value taken after the first `=`.

/// Builds the expected parse result. Env pairs are `(name, value)`.
fn bc(env: &[(&str, &str)], program: &str, args: &[&str]) -> BackendCommand {
    BackendCommand {
        env: env
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
        program: program.to_string(),
        args: args.iter().map(|a| a.to_string()).collect(),
    }
}

/// Parses `s` and returns the error text. Panics if the parse succeeds.
fn parse_err(s: &str) -> String {
    match BackendCommand::parse(s) {
        Ok(cmd) => panic!("expected an error for {s:?}, got {cmd:?}"),
        Err(e) => e.to_string(),
    }
}

/// Parses `s`, panicking with the error text if it fails.
fn parse_ok(s: &str) -> BackendCommand {
    match BackendCommand::parse(s) {
        Ok(cmd) => cmd,
        Err(e) => panic!("parse {s:?} failed: {e}"),
    }
}

#[test]
fn v01_bare_program() {
    assert_eq!(parse_ok("prog"), bc(&[], "prog", &[]));
}

#[test]
fn v02_absolute_program_with_arguments() {
    assert_eq!(
        parse_ok("/usr/bin/mootx01 serve --db /tmp/x"),
        bc(&[], "/usr/bin/mootx01", &["serve", "--db", "/tmp/x"])
    );
}

#[test]
fn v03_separators_collapse() {
    // Two spaces, then a tab between `a` and `b`, with spaces around the whole line.
    assert_eq!(
        parse_ok("  prog   a\tb  "),
        bc(&[], "prog", &["a", "b"])
    );
}

#[test]
fn v04_quoted_program_path() {
    assert_eq!(
        parse_ok(r#""/Applications/My App/mootx01" serve"#),
        bc(&[], "/Applications/My App/mootx01", &["serve"])
    );
}

#[test]
fn v05_quoted_arguments() {
    assert_eq!(
        parse_ok(r#"prog 'a b' "c d""#),
        bc(&[], "prog", &["a b", "c d"])
    );
}

#[test]
fn v06_backslash_escapes_space() {
    assert_eq!(parse_ok(r"prog a\ b"), bc(&[], "prog", &["a b"]));
}

#[test]
fn v07_escaped_double_quote() {
    // The input is: prog "say \"hi\""
    assert_eq!(
        parse_ok("prog \"say \\\"hi\\\"\""),
        bc(&[], "prog", &["say \"hi\""])
    );
}

#[test]
fn v08_single_quote_backslash() {
    assert_eq!(parse_ok(r"prog 'a\b'"), bc(&[], "prog", &["a\\b"]));
}

#[test]
fn v09_double_quote_backslash() {
    assert_eq!(parse_ok(r#"prog "a\b""#), bc(&[], "prog", &["a\\b"]));
}

#[test]
fn v10_empty_quoted_tokens() {
    assert_eq!(
        parse_ok("prog '' \"\""),
        bc(&[], "prog", &["", ""])
    );
}

#[test]
fn v11_adjacent_pieces_concatenate() {
    assert_eq!(parse_ok(r#"prog a"b c"d"#), bc(&[], "prog", &["ab cd"]));
}

#[test]
fn v12_environment_prefix() {
    assert_eq!(
        parse_ok(r#"FOO=1 BAR="x y" prog --flag"#),
        bc(&[("FOO", "1"), ("BAR", "x y")], "prog", &["--flag"])
    );
}

#[test]
fn v13_assignment_after_program_is_argument() {
    // `A=2` follows the program name, so it is an argument and not an env pair.
    assert_eq!(
        parse_ok("FOO=1 prog A=2"),
        bc(&[("FOO", "1")], "prog", &["A=2"])
    );
}

#[test]
fn v14_empty_assignment_value() {
    assert_eq!(
        parse_ok("EMPTY= prog"),
        bc(&[("EMPTY", "")], "prog", &[])
    );
}

#[test]
fn v15_value_keeps_equals() {
    assert_eq!(parse_ok("K=a=b prog"), bc(&[("K", "a=b")], "prog", &[]));
}

#[test]
fn v16_dash_program_refused() {
    assert!(
        parse_err("-i prog").contains("invalid program name"),
        "V16 error text"
    );
}

#[test]
fn v17_non_identifier_assignment_refused() {
    assert!(
        parse_err("1X=y prog").contains("invalid program name"),
        "V17 error text"
    );
}

#[test]
fn v18_empty_program_refused() {
    assert!(
        parse_err("'' prog").contains("invalid program name"),
        "V18 error text"
    );
}

#[test]
fn v19_empty_command_refused() {
    assert!(parse_err("").contains("empty command"), "V19 empty");
}

#[test]
fn v19_whitespace_only_command_refused() {
    assert!(parse_err("   ").contains("empty command"), "V19 blank");
}

#[test]
fn v20_assignments_only_refused() {
    assert!(parse_err("FOO=1").contains("empty command"), "V20 error text");
}

#[test]
fn v21_unclosed_single_quote() {
    assert!(
        parse_err("prog 'unterminated").contains("unterminated quote"),
        "V21 error text"
    );
}

#[test]
fn v22_unclosed_double_quote() {
    assert!(
        parse_err("prog \"unterminated").contains("unterminated quote"),
        "V22 error text"
    );
}

#[test]
fn v23_trailing_backslash_refused() {
    assert!(
        parse_err(r"prog x\").contains("trailing backslash"),
        "V23 error text"
    );
}

#[test]
fn v24_trailing_backslash_inside_unclosed_quote() {
    let err = parse_err(r#"prog "abc\"#);
    assert!(err.contains("unterminated quote"), "V24 error text: {err}");
}
