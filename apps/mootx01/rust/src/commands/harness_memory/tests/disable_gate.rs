// codechi:test zit
use super::super::*;
use super::support::*;
use std::io::Cursor;

const QUESTION: &str = "Disable Harness Memory Mode and restore auto-memory? [y/N] ";
const CANCELLED: &str = "Cancelled — no changes made.\n";

#[test]
fn decide_disable_rows() {
    let enabled = merge_settings(json!({}), HOOK_PATH);
    let proceed = || DisableDecision::Proceed(enabled.clone());
    let asked_cancelled = format!("{QUESTION}{CANCELLED}");
    let rows: [(&str, &Value, bool, &str, DisableDecision, &str, u64); 7] = [
        ("not enabled", &json!({}), false, "y", DisableDecision::NotEnabled,
            "Harness Memory Mode is not currently enabled — nothing to disable.\n", 0),
        ("enabled, --yes", &enabled, true, "n", proceed(), "", 0),
        ("answer y", &enabled, false, "y\n", proceed(), QUESTION, 2),
        ("answer YES", &enabled, false, "YES", proceed(), QUESTION, 3),
        ("answer n", &enabled, false, "n", DisableDecision::Cancelled, &asked_cancelled, 1),
        ("empty answer", &enabled, false, "\n", DisableDecision::Cancelled, &asked_cancelled, 1),
        ("EOF", &enabled, false, "", DisableDecision::Cancelled, &asked_cancelled, 0),
    ];
    for (name, settings, yes, answer, expected, written, consumed) in rows {
        let mut input = Cursor::new(answer.as_bytes());
        let mut out = Vec::new();
        let decision = decide_disable(|| Ok(settings.clone()), HOOK_PATH, yes, &mut input, &mut out);
        assert_eq!(decision, Ok(expected), "{name}");
        assert_eq!(String::from_utf8(out).unwrap(), written, "{name}");
        assert_eq!(input.position(), consumed, "{name}");
    }
}

#[test]
fn decide_disable_read_error() {
    let mut input = Cursor::new("y\n".as_bytes());
    let mut out = Vec::new();
    let result = decide_disable(|| Err("boom".to_string()), HOOK_PATH, false, &mut input, &mut out);
    assert_eq!(result, Err("boom".to_string()));
    assert!(out.is_empty());
    assert_eq!(input.position(), 0);
}
