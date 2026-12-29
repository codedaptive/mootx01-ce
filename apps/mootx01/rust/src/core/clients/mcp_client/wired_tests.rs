// codechi:test rit
use crate::core::clients::supported;
use crate::core::clients::test_support::tmp_home;

#[test]
fn json_wired_detects_mcp_servers_entry() {
    let home = tmp_home("json");
    let cfg = home.join(".claude.json");
    std::fs::write(&cfg, br#"{"mcpServers":{"mootx01":{"type":"http","url":"http://127.0.0.1:4242"}}}"#).unwrap();
    let cc = supported().into_iter().find(|c| c.id == "claude-code").unwrap();
    assert!(cc.wired(&home));
    std::fs::write(&cfg, br#"{"mcpServers":{}}"#).unwrap();
    assert!(!cc.wired(&home));
}

#[test]
fn toml_wired_detects_table_header() {
    let home = tmp_home("toml");
    std::fs::create_dir_all(home.join(".codex")).unwrap();
    std::fs::write(
        home.join(".codex/config.toml"),
        "model = \"o3\"\n\n[mcp_servers.mootx01]\nurl = \"http://127.0.0.1:4242\"\n",
    )
    .unwrap();
    let cx = supported().into_iter().find(|c| c.id == "codex").unwrap();
    assert!(cx.wired(&home));
}

/// A CRLF Codex config: the `[mcp_servers.mootx01]` header line carries a
/// trailing `\r`, and `wired` must still find it after trimming. Swift's
/// `MCPClient.wired` (MCPClient+Config.swift) must agree.
#[test]
fn toml_wired_detects_crlf_table_header() {
    let home = tmp_home("toml-crlf");
    std::fs::create_dir_all(home.join(".codex")).unwrap();
    std::fs::write(
        home.join(".codex/config.toml"),
        "model = \"o3\"\r\n\r\n[mcp_servers.mootx01]\r\nurl = \"http://127.0.0.1:4242\"\r\n",
    )
    .unwrap();
    let cx = supported().into_iter().find(|c| c.id == "codex").unwrap();
    assert!(cx.wired(&home));
}

#[test]
fn yaml_wired_is_file_existence() {
    let home = tmp_home("yaml");
    let cont = supported().into_iter().find(|c| c.id == "continue").unwrap();
    assert!(!cont.wired(&home));
    std::fs::create_dir_all(home.join(".continue/mcpServers")).unwrap();
    std::fs::write(home.join(".continue/mcpServers/mootx01.yaml"), "type: streamable-http\n").unwrap();
    assert!(cont.wired(&home));
}
