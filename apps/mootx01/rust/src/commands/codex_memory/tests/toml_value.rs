// codechi:test zut
use super::super::*;

// ── TOML line scanner ────────────────────────────────────────────────────

#[test]
fn toml_value_finds_key_in_table() {
    let text = "[features]\nmemories = false\n";
    assert_eq!(toml_value(text, "features", "memories"), Some("false"));
}

#[test]
fn toml_value_absent_key_returns_none() {
    let text = "[features]\nother = true\n";
    assert_eq!(toml_value(text, "features", "memories"), None);
}

#[test]
fn toml_value_absent_table_returns_none() {
    let text = "[other]\nmemories = true\n";
    assert_eq!(toml_value(text, "features", "memories"), None);
}

#[test]
fn toml_value_skips_comments() {
    let text = "[features]\n# memories = true\nmemories = false\n";
    assert_eq!(toml_value(text, "features", "memories"), Some("false"));
}

#[test]
fn toml_value_multiple_tables() {
    let text = "[features]\nmemories = false\n[memories]\ngenerate_memories = false\nuse_memories = false\n";
    assert_eq!(toml_value(text, "features", "memories"), Some("false"));
    assert_eq!(toml_value(text, "memories", "generate_memories"), Some("false"));
    assert_eq!(toml_value(text, "memories", "use_memories"), Some("false"));
}

/// CRLF twin of `toml_value_multiple_tables`. `lines()` removes the `\r`
/// before the scanner sees a header or a value, so the values come back
/// trimmed. Swift's `CodexNativeMemorySettings.value` must return the same.
#[test]
fn toml_value_reads_crlf_line() {
    let text = "[features]\r\nmemories = false\r\n[memories]\r\ngenerate_memories = false\r\nuse_memories = true\r\n";
    assert_eq!(toml_value(text, "features", "memories"), Some("false"));
    assert_eq!(toml_value(text, "memories", "generate_memories"), Some("false"));
    assert_eq!(toml_value(text, "memories", "use_memories"), Some("true"));
}
