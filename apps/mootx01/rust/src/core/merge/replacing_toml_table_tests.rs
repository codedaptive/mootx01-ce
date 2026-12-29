// codechi:test zut
use super::*;

// --- TOML conformance vectors (byte-exact vs Swift replacingTOMLTable) ---

#[test]
fn toml_replace_preserves_other_content_verbatim() {
    let existing = "# my codex config\nmodel = \"o3\"\n\n[profiles.fast]\nmodel = \"o4-mini\"\n\n[mcp_servers.mootx01]\nurl = \"http://127.0.0.1:9999\"\n\n[mcp_servers.other]\ncommand = \"x\"\n";
    let got = replacing_toml_table(
        existing,
        "[mcp_servers.mootx01]",
        "[mcp_servers.mootx01]\nurl = \"http://127.0.0.1:4242\"",
    );
    let want = "# my codex config\nmodel = \"o3\"\n\n[profiles.fast]\nmodel = \"o4-mini\"\n\n[mcp_servers.other]\ncommand = \"x\"\n\n[mcp_servers.mootx01]\nurl = \"http://127.0.0.1:4242\"\n";
    assert_eq!(got, want);
}

#[test]
fn toml_replace_consumes_child_subtables() {
    let existing = "[mcp_servers.mootx01]\nurl = \"old\"\n\n[mcp_servers.mootx01.headers]\nx = \"1\"\n\n[other]\nk = \"v\"\n";
    let got = replacing_toml_table(
        existing,
        "[mcp_servers.mootx01]",
        "[mcp_servers.mootx01]\nurl = \"new\"",
    );
    assert_eq!(got, "[other]\nk = \"v\"\n\n[mcp_servers.mootx01]\nurl = \"new\"\n");
}

#[test]
fn toml_replace_on_empty_input_is_just_the_table() {
    let got = replacing_toml_table("", "[mcp_servers.mootx01]", "[mcp_servers.mootx01]\nurl = \"u\"");
    assert_eq!(got, "[mcp_servers.mootx01]\nurl = \"u\"\n");
}
