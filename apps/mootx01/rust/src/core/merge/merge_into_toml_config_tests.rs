// codechi:test rit
use super::*;
use super::super::test_support::{client, tmp, CRLF_CODEX_CONFIG};

#[test]
fn toml_escaping_cases_config() {
    let cases = [
        (r"C:\Users\bob\.mootx01\bin\mootx01.exe", r#"command = "C:\\Users\\bob\\.mootx01\\bin\\mootx01.exe""#),
        (r#"/home/o"x/bin/mootx01"#, r#"command = "/home/o\"x/bin/mootx01""#),
    ];
    let mut actual = Vec::new();
    for (binary, _) in cases {
        let dir = tmp("toml-config-escape");
        let path = dir.join("config.toml");
        merge_into_toml_config(&path, &client("claude-desktop"), "mootx01", binary, "http://u").unwrap();
        let text = std::fs::read_to_string(path).unwrap();
        actual.push(text.lines().find(|line| line.starts_with("command = ")).unwrap().to_string());
    }
    assert_eq!(actual, cases.map(|(_, expected)| expected));
}

#[test]
fn toml_merge_refuses_json_fingerprint() {
    let dir = tmp("toml-json");
    let p = dir.join("config.toml");
    std::fs::write(&p, br#"{"mcpServers":{"mootx01":{}}}"#).unwrap();
    let err = merge_into_toml_config(&p, &client("codex"), "mootx01", "/b", "http://u")
        .unwrap_err();
    assert!(matches!(err, MergeError::MalformedConfig { .. }));
}

/// Merge on the CRLF input. The old mootx01 table is dropped and the new one
/// is appended at the end, the same move `toml_replace_preserves_other_content_verbatim`
/// checks. Foreign
/// lines keep their `\r`. The
/// separator line and the appended table are LF-only, because
/// `replacing_toml_table` joins with `\n` and only preserved lines carry a
/// `\r`. These bytes are the Rust reference; Swift must produce them exactly.
#[test]
fn toml_merge_replaces_crlf_table_in_place() {
    let dir = tmp("toml-crlf-merge");
    let p = dir.join("config.toml");
    std::fs::write(&p, CRLF_CODEX_CONFIG).unwrap();
    merge_into_toml_config(&p, &client("codex"), "mootx01", "/b", "http://127.0.0.1:4242").unwrap();
    assert_eq!(
        std::fs::read_to_string(&p).unwrap(),
        "# my codex config\r\nmodel = \"o3\"\r\n\r\n[profiles.fast]\r\nmodel = \"o4-mini\"\r\n\r\n[mcp_servers.other]\r\ncommand = \"x\"\r\n\n[mcp_servers.mootx01]\nurl = \"http://127.0.0.1:4242\"\n"
    );
}
