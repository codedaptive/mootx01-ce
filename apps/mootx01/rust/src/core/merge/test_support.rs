//! Fixtures shared by the `merge` tests.

use crate::core::clients;
use crate::test_support::ScratchDir;

pub(super) fn tmp(tag: &str) -> ScratchDir {
    let d = ScratchDir::new(&format!("mootx01-merge-{tag}"));
    std::fs::create_dir_all(&d).unwrap();
    d
}

pub(super) fn client(id: &str) -> clients::McpClient {
    clients::supported().into_iter().find(|c| c.id == id).unwrap()
}

/// CRLF input shared by the two CRLF TOML writer vectors: the same three
/// tables as `toml_replace_preserves_other_content_verbatim` (a foreign
/// table, the old mootx01 table, a foreign table), every line ending CRLF.
pub(super) const CRLF_CODEX_CONFIG: &str = "# my codex config\r\nmodel = \"o3\"\r\n\r\n[profiles.fast]\r\nmodel = \"o4-mini\"\r\n\r\n[mcp_servers.mootx01]\r\nurl = \"http://127.0.0.1:9999\"\r\n\r\n[mcp_servers.other]\r\ncommand = \"x\"\r\n";
