// codechi:test zut
// This file is the body of the `tests` module of settings.rs, wired by
// `#[cfg(test)] #[path = "settings/settings_tests.rs"] mod tests;`, so `super` is `settings`.

use super::set_at_paths::set_at_paths;
use super::*;
use serde_json::{json, Map, Value};

#[test]
fn parse_settings_empty_release_catalog_reads_the_default() {
    assert_eq!(parse_settings(r#"{"models":{"release_catalog":""}}"#).models_release_catalog,
        DEFAULT_MODELS_RELEASE_CATALOG);
}

#[test]
fn parse_settings_extracts_daemon_stats_store() {
    let json = r#"{"daemon":{"stats_store":"/tmp/test.sqlite"}}"#;
    let s = parse_settings(json);
    assert_eq!(s.daemon_stats_store.as_deref(), Some("/tmp/test.sqlite"));
}

#[test]
fn parse_settings_absent_key_returns_none() {
    let json = r#"{"daemon":{}}"#;
    let s = parse_settings(json);
    assert!(s.daemon_stats_store.is_none());
}

#[test]
fn parse_settings_empty_string_is_absent() {
    let json = r#"{"daemon":{"stats_store":""}}"#;
    let s = parse_settings(json);
    assert!(s.daemon_stats_store.is_none());
}

#[test]
fn parse_settings_reads_fact_extraction_onnx_asset_and_ignores_gguf() {
    let full = ProductSettings {
        fact_extraction_native_package: Some("/pkg".to_owned()),
        fact_extraction_onnx_asset: Some("/models/tiny".to_owned()),
        fact_extraction_tokenizer: Some("/models/tokenizer.json".to_owned()),
        fact_extraction_model_version: Some("q8-2026-09-14".to_owned()),
        ..ProductSettings::default()
    };
    let rows = [
        (r#"{"fact_extraction":{"native_package":"/pkg","onnx_asset":"/models/tiny",
            "tokenizer":"/models/tokenizer.json","model_version":"q8-2026-09-14"}}"#, full.clone()),
        (r#"{"fact_extraction":{"native_package":"/pkg","gguf":"/m.gguf","onnx_asset":"/models/tiny",
            "tokenizer":"/models/tokenizer.json","model_version":"q8-2026-09-14"}}"#, full),
        (r#"{"daemon":{}}"#, ProductSettings::default()),
        (r#"{"fact_extraction":{"onnx_asset":""}}"#, ProductSettings::default()),
        (r#"{"fact_extraction":{"onnx_asset":7}}"#, ProductSettings::default()),
        (r#"{"fact_extraction":{"gguf":"/x"}}"#, ProductSettings::default()),
        (r#"{"fact_extraction":{"native_package":"","onnx_asset":"","tokenizer":"","model_version":""}}"#,
            ProductSettings::default()),
    ];
    for (json, want) in rows {
        assert_eq!(parse_settings(json), want, "{json}");
    }
}

fn run(start: Value, pairs: &[(&[&str], &str)]) -> Result<Value, String> {
    let Value::Object(mut root) = start else { panic!("start must be an object") };
    set_at_paths(&mut root, pairs).map(|()| Value::Object(root))
}

#[test]
fn set_at_paths_rows() {
    let rows: &[(&str, Value, &[(&[&str], &str)], Result<Value, &str>)] = &[
        (
            "depth 3 creates parents and keeps siblings",
            json!({"a": {"x": "1"}, "s": "keep"}),
            &[(&["a", "b", "c", "d"], "v")],
            Ok(json!({"a": {"x": "1", "b": {"c": {"d": "v"}}}, "s": "keep"})),
        ),
        (
            "object leaf is overwritten",
            json!({"a": {"k": {"z": 1}, "o": 2}}),
            &[(&["a", "k"], "v")],
            Ok(json!({"a": {"k": "v", "o": 2}})),
        ),
        (
            "number leaf is overwritten",
            json!({"a": {"k": 5}}),
            &[(&["a", "k"], "v")],
            Ok(json!({"a": {"k": "v"}})),
        ),
        (
            "a dotted segment is one key",
            json!({}),
            &[(&["a", "p.q", "k"], "v")],
            Ok(json!({"a": {"p.q": {"k": "v"}}})),
        ),
        (
            "second pair refused names its parent",
            json!({"x": "s"}),
            &[(&["a", "k"], "v"), (&["x", "y", "k"], "w")],
            Err("config.json x is not a JSON object"),
        ),
        (
            "one segment is refused",
            json!({}),
            &[(&["a"], "v")],
            Err("config.json key path must name a section and a key"),
        ),
        (
            "empty path is refused",
            json!({}),
            &[(&[], "v")],
            Err("config.json key path must name a section and a key"),
        ),
        (
            "two refusing parents: the first is reported",
            json!({"x": "s", "y": "t"}),
            &[(&["x", "k"], "v"), (&["y", "k"], "w")],
            Err("config.json x is not a JSON object"),
        ),
        (
            "two refusing parents reversed: the first is reported",
            json!({"x": "s", "y": "t"}),
            &[(&["y", "k"], "w"), (&["x", "k"], "v")],
            Err("config.json y is not a JSON object"),
        ),
        (
            "short path before a refusing parent",
            json!({"x": "s"}),
            &[(&["a"], "v"), (&["x", "k"], "w")],
            Err("config.json key path must name a section and a key"),
        ),
        (
            "refusing parent before a short path",
            json!({"x": "s"}),
            &[(&["x", "k"], "w"), (&["a"], "v")],
            Err("config.json x is not a JSON object"),
        ),
    ];
    for (name, start, pairs, expected) in rows {
        let expected = expected.clone().map_err(String::from);
        assert_eq!(run(start.clone(), pairs), expected, "{name}");
    }
}

#[test]
fn set_at_paths_refuses_non_object_parent() {
    let reasons = [
        "config.json a is not a JSON object",
        "config.json a.b is not a JSON object",
        "config.json a.b.c is not a JSON object",
    ];
    let segments = ["a", "b", "c"];
    for blocker in [json!("s"), json!([1]), Value::Null, json!(3)] {
        for depth in 1..=3 {
            let mut start = blocker.clone();
            for segment in segments[..depth].iter().rev() {
                let mut map = Map::new();
                map.insert((*segment).to_owned(), start);
                start = Value::Object(map);
            }
            let actual = run(start, &[(&["a", "b", "c", "k"], "v")]);
            assert_eq!(actual, Err(reasons[depth - 1].to_owned()), "{blocker} at depth {depth}");
        }
    }
}

#[test]
fn parse_settings_reads_fact_extraction_cadence() {
    assert_eq!(ProductSettings::default().duty_fact_extraction_cadence_seconds, 3600);
    let rows = [
        (r#"{}"#, 3600),
        (r#"{"duties":{"fact_extraction_cadence_seconds":0}}"#, 3600),
        (r#"{"duties":{"fact_extraction_cadence_seconds":-5}}"#, 3600),
        (r#"{"duties":{"fact_extraction_cadence_seconds":"abc"}}"#, 3600),
        (r#"{"duties":{"fact_extraction_cadence_seconds":120}}"#, 120),
    ];
    for (input, expected) in rows {
        assert_eq!(parse_settings(input).duty_fact_extraction_cadence_seconds, expected, "{input}");
    }
}
